//! Bootstrap an existing local working directory. No arbitrary path argument.
use crate::data::*;
use rusqlite::Connection;
use serde_json::{Value,json};
use std::{fs,io::Read,collections::BTreeMap,os::windows::fs::MetadataExt,path::{Path,PathBuf}};

const HELP:&str="project check|add [--edit] [--create] [--profile <ad>]... [--approved-only]";

struct Options { check:bool, only:bool, edit:bool, create:bool, names:Vec<String> }

fn parse(args:&[String])->Result<Options>{
    let Some((action,mut rest))=args.split_first() else{return Err(HELP.into())};
    if !matches!(action.as_str(),"check"|"add"){return Err(HELP.into())}
    let mut o=Options{check:action=="check",only:false,edit:false,create:false,names:vec![]};
    while let Some((flag,tail))=rest.split_first(){
        rest=tail;
        match flag.as_str(){
            "--approved-only"=>o.only=true,
            "--edit"=>o.edit=true,
            "--create"=>o.create=true,
            "--profile" if !tail.is_empty() && !tail[0].starts_with("--")=>{
                o.names.push(tail[0].clone());rest=&tail[1..];
            }
            _=>return Err(HELP.into()),
        }
    }
    Ok(o)
}

fn local_root(dir:&Path)->Result<(PathBuf,String)>{
    let root=folder(dir)?;
    let clean=root.to_str().and_then(|s|s.strip_prefix(r"\\?\")).ok_or("Yerel bir klasör seçin.")?;
    let path=PathBuf::from(clean);
    if !matches!(path.components().next(),Some(std::path::Component::Prefix(p)) if matches!(p.kind(),std::path::Prefix::Disk(_)))
        || path.file_name().is_none() || !dir.to_string_lossy().trim_start_matches(r"\\?\").eq_ignore_ascii_case(clean)
        || clean.chars().any(|c|c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')) {
        return Err("Sürücü kökü, ağ yolu veya bağlantı kullanılamaz.".into())
    }
    let path=clean.to_owned();
    Ok((root,path))
}

fn candidate(cfg:&Config,root:&Path,path:&str,o:&Options)->Result<Project>{
    if !cfg.external {return Err("Ayarlar → Harici yönetici → Yerel komutlara izin ver kapalı.".into())}
    let name=root.file_name().and_then(|n|n.to_str()).ok_or("Klasör adı geçersiz.")?;
    for other in &cfg.projects {
        let p=folder(Path::new(&other.path)).unwrap_or_else(|_|PathBuf::from(&other.path));
        let normalized=|s:&Path|PathBuf::from(s.to_string_lossy().trim_start_matches(r"\\?\").to_lowercase());
        let a=normalized(&p);
        let b=normalized(root);
        if a.starts_with(&b) || b.starts_with(&a) || same(&other.name,name) {
            return Err("Kayıtlı proje ile çakışan klasör veya ad. İzinler değişmedi.".into())
        }
    }
    let mut grants=BTreeMap::new();
    for p in &cfg.profiles {
        if p.project!=0 || !p.access.read || !matches!(p.provider.as_str(),"Codex"|"Claude"|"Gemini"|"LMStudio"){continue}
        if o.names.is_empty() || o.names.iter().any(|n|same(n,&p.name)){
            grants.insert(p.id,Grant{edit:(o.edit || cfg.open_new) && p.access.edit,create:o.create || cfg.open_new});
        }
    }
    if grants.is_empty() || (!o.names.is_empty() && o.names.len()!=grants.len()){
        return Err("Seçilen profiller uygun değil veya yineleniyor.".into())
    }
    let allow_edits=grants.values().any(|g|g.edit || g.create);
    Ok(Project{name:name.into(),path:path.into(),external:true,allow_edits,wide:cfg.open_new,grants:Some(grants),..Default::default()})
}

fn confirm(cfg:&Config,q:&Project)->bool{
    #[link(name="user32")]
    extern "system" {fn MessageBoxW(hwnd:*mut std::ffi::c_void,text:*const u16,title:*const u16,flags:u32)->i32;}
    let en=cfg.language!="tr";
    let mut msg=if en {"Allow local commands for this project?\n"}else{"Bu proje için yerel komutlara izin verilsin mi?\n"}.to_string();
    msg.push_str(&q.path);
    msg.push_str(if en {"\n\nOther processes under your Windows account can also use this project. No separate terminal.\n"}
        else{"\n\nAynı Windows kullanıcısının diğer işlemleri de bu projeyi kullanabilir. Ayrı terminal kapalı kalır.\n"});
    for p in cfg.profiles.iter().filter(|p|p.in_project(q)){
        let a=p.rights(q);
        msg.push_str(&format!("\n{} · {}{}{}",p.name,if en {"Read"}else{"Oku"},
            if !a.edit {""}else if en {" + Edit"}else{" + Düzenle"},
            if !a.create {""}else if en {" + Create"}else{" + Oluştur"}));
    }
    let wide=|s:&str|s.encode_utf16().chain([0]).collect::<Vec<_>>();
    // YES/NO, warning, default No. A failed or closed dialog is never approval.
    unsafe {MessageBoxW(std::ptr::null_mut(),wide(&msg).as_ptr(),wide("Accora").as_ptr(),0x104|0x30|0x10000)==6}
}

fn approved(file:&Path,request:&Value)->bool{
    let mut bytes=vec![];
    let Ok(f)=crate::edits::open_source(file,false) else{return false};
    if f.take(32769).read_to_end(&mut bytes).is_err() || bytes.len()>32768 {return false}
    let Ok(v)=serde_json::from_slice::<Value>(&bytes) else{return false};
    let t=now();
    v["request"]==*request && v["expires"].as_u64().is_some_and(|n|n>t && n-t<=86400)
}

pub fn cli(db:&mut Connection,args:&[String])->Result<Value>{
    let dir=std::env::current_dir().map_err(err)?;
    let file=root()?.join("project-once.json");
    register(db,&dir,args,&file,confirm)
}

fn register(db:&mut Connection,dir:&Path,args:&[String],file:&Path,ask:impl FnOnce(&Config,&Project)->bool)->Result<Value>{
    let opts=parse(args)?;
    let (root,path)=local_root(dir)?;
    let lock=crate::edits::root_guard(&root)?;
    let mut cfg=Config::read(db)?;
    if let Some(q)=cfg.projects.iter().find(|q|folder(Path::new(&q.path)).ok().as_ref()==Some(&root)){
        if !q.external || !cfg.external {return Err("Klasör kayıtlı ancak yerel erişim kapalı. Ayarlar'dan kontrol edin.".into())}
        return Ok(json!({"registered":true,"added":false,"project":q.name,"path":q.path,"allow_edits":q.allow_edits}))
    }
    let q=candidate(&cfg,&root,&path,&opts)?;
    let request=json!({"path":path,"created":lock.metadata().map_err(err)?.creation_time().to_string(),
        "grants":q.grants,"edit":opts.edit,"create":opts.create});
    let permit=approved(file,&request);
    if opts.check {
        return Ok(json!({"registered":false,"approved":permit,"request":request}))
    }
    if !permit && (opts.only || !ask(&cfg,&q)){return Err("Bu klasör ve izinler için onay alınmadı. Proje eklenmedi.".into())}
    if folder(dir)?!=root {return Err("Proje klasörü değişti.".into())}
    if permit {
        // One request, one consumption, even if two CLI instances race.
        if !approved(file,&request) {return Err("Onay değişti.".into())}
        fs::remove_file(file).map_err(err)?;
    }
    let info=json!({"registered":true,"added":true,"project":q.name,"path":q.path,"allow_edits":q.allow_edits,
        "profiles":q.grants.as_ref().map(|g|g.len())});
    cfg.projects.push(q);
    cfg.save(db)?;
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup()->(Connection,PathBuf,PathBuf){
        let db=database(Path::new(":memory:")).unwrap();
        let mut cfg=Config{next:5,external:true,..Default::default()};
        for id in 1..=3 {
            cfg.profiles.push(Profile{id,name:format!("p{id}"),provider:"Codex".into(),
                access:Access{edit:true,terminal:true,..Default::default()},..Default::default()});
        }
        cfg.write(&db).unwrap();
        let path=std::env::current_dir().unwrap();
        let file=std::env::temp_dir().join(format!("accora-project-{}-{}.json",std::process::id(),std::thread::current().name().unwrap_or("test").rsplit(':').next().unwrap()));
        (db,path,file)
    }

    fn args(s:&str)->Vec<String>{s.split_whitespace().map(String::from).collect()}

    #[test]
    fn exact_once_no_global_grants(){
        use std::io::Write;
        let (mut db,path,file)=setup();
        let check=args("check --edit --create --profile p1");
        let add=args("add --edit --create --profile p1 --approved-only");
        let no=|_:&Config,_:&Project|panic!("no dialog");
        let info=register(&mut db,&path,&check,&file,no).unwrap();
        assert_eq!(info["approved"],false);
        assert!(Config::read(&db).unwrap().projects.is_empty());
        assert!(register(&mut db,&path,&add,&file,no).is_err());
        {
            let mut f=fs::File::create_new(&file).unwrap();
            write!(f,"{}",json!({"expires":now()+3600,"request":info["request"]})).unwrap();
        }
        assert!(register(&mut db,&path.join("src"),&add,&file,no).is_err());
        assert!(register(&mut db,&path,&args("add --edit --create --approved-only"),&file,no).is_err());
        assert!(register(&mut db,&path,&args("add --edit --profile p1 --approved-only"),&file,no).is_err());
        assert_eq!(register(&mut db,&path,&check,&file,no).unwrap()["approved"],true);
        assert_eq!(register(&mut db,&path,&add,&file,no).unwrap()["added"],true);
        assert!(!file.exists());
        assert_eq!(register(&mut db,&path,&args("add --create"),&file,no).unwrap()["added"],false);
        let cfg=Config::read(&db).unwrap();
        assert_eq!(cfg.projects.len(),1);
        let q=cfg.from_dir(&path).unwrap();
        let p=cfg.profile(1).unwrap();
        assert_eq!(p.rights(q),Access{read:true,edit:true,create:true,terminal:false});
        assert!(!p.access.create && p.access.terminal);
        assert!(!p.rights(&Project{id:99,..Default::default()}).create);
        assert!(!cfg.profile(2).unwrap().in_project(q));
        assert!(crate::reader::Reader::authorized(&cfg,2,q.id,"local").is_err());
        assert!(crate::reader::Reader::authorized(&cfg,1,q.id,"terminal").is_err());
        assert!(crate::reader::Reader::authorized(&cfg,1,q.id,"local").is_ok());
        let mut request=crate::jobs::Request{project:q.id,profile:2,edit:true,..Default::default()};
        assert!(crate::jobs::choose(&cfg,q,&request,&[]).is_err());
        request.profile=1;
        assert!(crate::jobs::choose(&cfg,q,&request,&[]).is_ok());
        let mut via_ui:Config=serde_json::from_value(json!(cfg)).unwrap();
        via_ui.projects[0].grants.as_mut().unwrap().clear();
        let revoked=via_ui.save(&mut db).unwrap();
        assert!(crate::jobs::choose(&revoked,&revoked.projects[0],&request,&[]).is_err());
        assert!(crate::reader::Reader::authorized(&revoked,1,q.id,"local").is_err());
    }

    #[test]
    fn open_new_gives_new_projects_and_profiles_full_authority(){
        let (mut db,path,file)=setup();
        let mut cfg=Config::read(&db).unwrap();
        cfg.open_new=true;
        cfg.write(&db).unwrap();
        register(&mut db,&path,&args("add"),&file,|_,_|true).unwrap();
        let cfg=Config::read(&db).unwrap();
        let q=&cfg.projects[0];
        assert!(q.wide && q.allow_edits);
        assert!(cfg.profile(1).unwrap().rights(q).create && cfg.profile(1).unwrap().rights(q).edit);
        let mut ui=cfg.clone();
        ui.profiles.push(Profile{name:"p9".into(),provider:"Claude".into(),
            access:Access{read:true,edit:true,..Default::default()},..Default::default()});
        let dir=std::env::temp_dir().join(format!("accora-new-{}",std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        ui.projects.push(Project{name:"window".into(),path:dir.display().to_string(),..Default::default()});
        let saved=ui.save(&mut db);
        std::fs::remove_dir_all(&dir).unwrap();
        let saved=saved.unwrap();
        assert!(saved.profiles.last().unwrap().access.create);
        let q=saved.projects.last().unwrap();
        assert!(q.external && q.wide && q.allow_edits);
    }

    #[test]
    fn enrollment_needs_consent_and_exact_working_directory(){
        let (mut db,path,file)=setup();
        let add=args("add");
        for cmd in ["add --terminal","add --install","add --delete","add ..","add --profile unknown","add --profile p1 --profile p1"]{
            assert!(register(&mut db,&path,&args(cmd),&file,|_,_|true).is_err());
        }
        assert!(register(&mut db,&path,&add,&file,|_,_|false).is_err());
        assert!(Config::read(&db).unwrap().projects.is_empty());
        let mut cfg=Config::read(&db).unwrap();
        cfg.external=false;
        cfg.write(&db).unwrap();
        assert!(register(&mut db,&path,&add,&file,|_,_|true).is_err());
        cfg.external=true;
        cfg.write(&db).unwrap();
        let v=register(&mut db,&path,&add,&file,|_,_|true).unwrap();
        assert_eq!(v["allow_edits"],false);
        assert!(register(&mut db,&path.join("src"),&args("add --create"),&file,|_,_|true).is_err());
        let cfg=Config::read(&db).unwrap();
        let q=cfg.from_dir(&path).unwrap();
        assert_eq!(cfg.profile(1).unwrap().rights(q),Access::default());
    }
}

//! Adds the current folder as a project after the user approves it in a window. No arbitrary path argument.
use crate::data::*;
use rusqlite::Connection;
use std::{collections::BTreeMap,path::{Path,PathBuf}};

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

fn candidate(cfg:&Config,root:&Path,path:&str)->Result<Project>{
    if !cfg.external {return Err("Accora komutları kapalı. Kullanıcı Accora penceresinde \"Claude ve Codex'e tanıt\" düğmesine basmalı.".into())}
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
        grants.insert(p.id,Grant{edit:cfg.open_new && p.access.edit,create:cfg.open_new});
    }
    if grants.is_empty() {return Err("Accora'da projeleri okuyabilen bir profil yok.".into())}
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
    if q.wide {msg.push_str(if en {"The accounts below may write files and run commands, including installs, in this folder.\n"}
        else{"Aşağıdaki hesaplar bu klasörde dosya yazabilir ve paket kurma dahil komut çalıştırabilir.\n"});}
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

/// The folder is not a project yet: show what it would allow and add it only on a yes.
pub fn ask(db:&mut Connection,dir:&Path)->Result<Config>{register(db,dir,confirm)}

fn register(db:&mut Connection,dir:&Path,ask:impl FnOnce(&Config,&Project)->bool)->Result<Config>{
    let (root,path)=local_root(dir)?;
    let _lock=crate::edits::root_guard(&root)?;
    let mut cfg=Config::read(db)?;
    if cfg.projects.iter().any(|q|folder(Path::new(&q.path)).is_ok_and(|p|root.starts_with(p))) {
        return Err("Bu proje için Accora komutları kapalı. Accora penceresinde projenin izinlerinden açılır.".into())
    }
    let q=candidate(&cfg,&root,&path)?;
    if !ask(&cfg,&q){return Err("Kullanıcı bu klasörü onaylamadı. Proje eklenmedi.".into())}
    if folder(dir)?!=root {return Err("Proje klasörü değişti.".into())}
    cfg.projects.push(q);
    cfg.save(db)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup()->(Connection,PathBuf){
        let db=database(Path::new(":memory:")).unwrap();
        let mut cfg=Config{next:5,external:true,..Default::default()};
        for id in 1..=3 {
            cfg.profiles.push(Profile{id,name:format!("p{id}"),provider:"Codex".into(),
                access:Access{edit:true,terminal:true,..Default::default()},..Default::default()});
        }
        cfg.write(&db).unwrap();
        (db,std::env::current_dir().unwrap())
    }

    #[test]
    fn a_new_folder_needs_one_yes_and_nothing_else(){
        let (mut db,path)=setup();
        assert!(register(&mut db,&path,|_,_|false).is_err());
        assert!(Config::read(&db).unwrap().projects.is_empty());
        let mut cfg=Config::read(&db).unwrap();
        cfg.external=false;
        cfg.write(&db).unwrap();
        assert!(register(&mut db,&path,|_,_|panic!("no window while commands are off")).is_err());
        cfg.external=true;
        cfg.write(&db).unwrap();
        // Without "full authority for new projects" the accounts may only read.
        let cfg=register(&mut db,&path,|_,_|true).unwrap();
        let q=cfg.from_dir(&path).unwrap();
        assert_eq!(cfg.profile(1).unwrap().rights(q),Access::default());
        assert!(cfg.from_dir(&path.join("src")).is_ok());
        let request=crate::jobs::Request{project:q.id,profile:1,edit:true,..Default::default()};
        assert!(crate::jobs::choose(&cfg,q,&request,&[]).is_err());
        assert!(crate::reader::Reader::authorized(&cfg,1,q.id,"terminal").is_err());
        assert!(crate::reader::Reader::authorized(&cfg,1,q.id,"local").is_ok());
        // A project whose access was turned off stays off.
        let mut closed=cfg.clone();
        closed.projects[0].external=false;
        let closed=closed.save(&mut db).unwrap();
        assert!(closed.from_dir(&path).is_err());
        assert!(register(&mut db,&path,|_,_|panic!("no window")).is_err());
    }

    #[test]
    fn open_new_gives_new_projects_and_profiles_full_authority(){
        let (mut db,path)=setup();
        let mut cfg=Config::read(&db).unwrap();
        cfg.open_new=true;
        cfg.write(&db).unwrap();
        let cfg=register(&mut db,&path,|_,q|{assert!(q.wide);true}).unwrap();
        let q=cfg.from_dir(&path).unwrap();
        assert!(q.allow_edits && q.wide);
        assert_eq!(cfg.profile(1).unwrap().rights(q),Access{read:true,edit:true,create:true,terminal:false});
        assert!(!cfg.profile(1).unwrap().access.create);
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
}

//! Adds the current folder as a project after the user approves it in a window. No arbitrary path argument.
use crate::data::*;
use rusqlite::Connection;
use serde_json::{json,Value};
use std::{collections::BTreeMap,path::{Path,PathBuf},sync::{Arc,Mutex}};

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

// Accounts the user can pick for a project.
fn eligible(cfg:&Config,project:u64)->Result<BTreeMap<u64,Grant>>{
    let list:BTreeMap<_,_>=cfg.profiles.iter().filter(|p|p.permits(project) && p.access.read
        && matches!(p.provider.as_str(),"Codex"|"Claude"|"Gemini"|"LMStudio")).map(|p|(p.id,Grant::default())).collect();
    if list.is_empty() {return Err("Accora'da projeleri okuyabilen bir profil yok.".into())}
    Ok(list)
}

fn candidate(cfg:&Config,root:&Path,path:&str)->Result<Project>{
    if !cfg.external {return Err("Accora komutları kapalı. Kullanıcı Accora penceresinde \"Uygulamalara tanıt\" düğmesine basmalı.".into())}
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
    let grants=eligible(cfg,0)?;
    Ok(Project{name:name.into(),path:path.into(),external:true,grants:Some(grants),..Default::default()})
}

#[tauri::command]
fn asked(question:tauri::State<'_,Value>)->Value {question.inner().clone()}

#[tauri::command]
fn answer(choice:Value,given:tauri::State<'_,Arc<Mutex<Value>>>,app:tauri::AppHandle) {
    *given.lock().unwrap()=choice;
    app.exit(0);
}

/// What the window shows. A new project preselects nothing, so work and personal accounts never mix by accident.
fn question(cfg:&Config,q:&Project)->Value {
    // A saved project has an id: show who works there now.
    let now=cfg.project(q.id).ok().filter(|_|q.id!=0);
    let level=match now {
        Some(n)=>if n.wide {"full"} else if n.allow_edits {"write"} else {"read"},
        None=>if cfg.open_new {"full"} else {"read"}};
    let profiles:Vec<_>=cfg.profiles.iter().filter(|p|p.in_project(q)).map(|p|json!({"id":p.id,"name":p.name,
        "provider":if p.provider=="LMStudio" {"LM Studio"} else {&p.provider},"edit":p.access.edit,"on":now.is_some_and(|n|p.in_project(n)),
        "week":p.quota.weekly.as_ref().map(|w|w.used.round())})).collect();
    json!({"path":q.path,"language":cfg.language,"level":level,"profiles":profiles})
}

// A failed or closed window is never approval.
fn window(cfg:&Config,q:&Project)->Value {
    let given=Arc::new(Mutex::new(Value::Null));
    let mut context=crate::context();
    let w=&mut context.config_mut().app.windows[0];
    w.url=tauri::WebviewUrl::App("approve.html".into());
    (w.width,w.height,w.min_width,w.min_height,w.always_on_top)=(540.0,780.0,Some(420.0),Some(520.0),true);
    if let Ok(app)=tauri::Builder::default().manage(question(cfg,q)).manage(given.clone())
        .invoke_handler(tauri::generate_handler![asked,answer]).build(context) {
        app.run_return(|_,_|{});
    }
    let choice=given.lock().unwrap().clone();
    choice
}

/// Keeps only the chosen accounts and gives all of them the chosen level.
fn apply(cfg:&Config,q:&mut Project,choice:&Value)->bool {
    let Some(ids)=choice["profiles"].as_array() else{return false};
    let (write,wide)=match choice["level"].as_str() {
        Some("read")=>(false,false),Some("write")=>(true,false),Some("full")=>(true,true),_=>return false};
    let grants=q.grants.get_or_insert_default();
    grants.retain(|id,_|ids.iter().any(|v|v.as_u64()==Some(*id)));
    for (id,g) in grants.iter_mut() {
        *g=Grant{edit:write && cfg.profile(*id).is_ok_and(|p|p.access.edit),create:write};
    }
    (q.wide,q.allow_edits)=(wide,write);
    !grants.is_empty()
}

/// The folder is not a project yet: let the user pick its accounts and add it only when they approve.
pub fn ask(db:&mut Connection,dir:&Path)->Result<Config>{register(db,dir,window)}

/// Opens the same window again for a saved project.
pub fn change(db:&mut Connection,dir:&Path)->Result<Config>{rechoose(db,dir,window)}

fn rechoose(db:&mut Connection,dir:&Path,ask:impl FnOnce(&Config,&Project)->Value)->Result<Config>{
    let mut cfg=Config::read(db)?;
    let mut q=cfg.from_dir(dir)?.clone();
    q.grants=Some(eligible(&cfg,q.id)?);
    let choice=ask(&cfg,&q);
    if !apply(&cfg,&mut q,&choice){return Err("Kullanıcı değişikliği onaylamadı. İzinler aynı kaldı.".into())}
    for p in &mut cfg.projects {if p.id==q.id {*p=q.clone()}}
    cfg.save(db)
}

fn register(db:&mut Connection,dir:&Path,ask:impl FnOnce(&Config,&Project)->Value)->Result<Config>{
    let (root,path)=local_root(dir)?;
    let _lock=crate::edits::root_guard(&root)?;
    let mut cfg=Config::read(db)?;
    if cfg.projects.iter().any(|q|folder(Path::new(&q.path)).is_ok_and(|p|root.starts_with(p))) {
        return Err("Bu proje için Accora komutları kapalı. Accora penceresinde projenin izinlerinden açılır.".into())
    }
    let mut q=candidate(&cfg,&root,&path)?;
    let choice=ask(&cfg,&q);
    if !apply(&cfg,&mut q,&choice){return Err("Kullanıcı bu klasörü onaylamadı. Proje eklenmedi.".into())}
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
        assert!(register(&mut db,&path,|_,_|Value::Null).is_err());
        assert!(Config::read(&db).unwrap().projects.is_empty());
        let mut cfg=Config::read(&db).unwrap();
        cfg.external=false;
        cfg.write(&db).unwrap();
        assert!(register(&mut db,&path,|_,_|panic!("no window while commands are off")).is_err());
        cfg.external=true;
        cfg.write(&db).unwrap();
        let none=register(&mut db,&path,|_,_|json!({"profiles":[],"level":"full"}));
        assert!(none.is_err() && Config::read(&db).unwrap().projects.is_empty());
        let cfg=register(&mut db,&path,|cfg,q|{
            let shown=question(cfg,q);
            assert_eq!((shown["level"].as_str(),shown["profiles"].as_array().unwrap().len()),(Some("read"),3));
            json!({"profiles":[1,2,99],"level":"read"})
        }).unwrap();
        let q=cfg.from_dir(&path).unwrap();
        assert_eq!(cfg.profile(1).unwrap().rights(q),Access::default());
        assert!(cfg.from_dir(&path.join("src")).is_ok());
        // The account left out does not exist here.
        assert!(cfg.profile(2).unwrap().in_project(q) && !cfg.profile(3).unwrap().in_project(q));
        assert_eq!(q.grants.as_ref().unwrap().len(),2);
        let request=crate::jobs::Request{project:q.id,profile:1,edit:true,..Default::default()};
        assert!(crate::jobs::choose(&cfg,q,&request,&[]).is_err());
        assert!(crate::reader::Reader::authorized(&cfg,1,q.id,"terminal").is_err());
        assert!(crate::reader::Reader::authorized(&cfg,1,q.id,"local").is_ok());
        // The window can be opened again: it shows the present choice, and closing it changes nothing.
        assert!(rechoose(&mut db,&path,|_,_|Value::Null).is_err());
        let more=rechoose(&mut db,&path,|cfg,q|{
            let shown=question(cfg,q);
            let on:Vec<_>=shown["profiles"].as_array().unwrap().iter().map(|p|p["on"]==true).collect();
            assert_eq!((shown["level"].as_str(),on),(Some("read"),vec![true,true,false]));
            json!({"profiles":[1,3],"level":"write"})
        }).unwrap();
        let q2=more.from_dir(&path).unwrap();
        assert!(q2.id==q.id && more.profile(3).unwrap().can_write(q2) && !more.profile(2).unwrap().in_project(q2));
        let cfg=more;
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
        // The level picked in the window wins over the setting, which only preselects it.
        let less=register(&mut db,&path,|cfg,q|{
            assert_eq!(question(cfg,q)["level"],"full");
            json!({"profiles":[1],"level":"write"})
        }).unwrap();
        let q=less.from_dir(&path).unwrap();
        assert!(q.allow_edits && !q.wide && less.profile(1).unwrap().can_write(q));
        let mut again=less.clone();
        again.projects.clear();
        again.save(&mut db).unwrap();
        let cfg=register(&mut db,&path,|_,_|json!({"profiles":[1,2,3],"level":"full"})).unwrap();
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

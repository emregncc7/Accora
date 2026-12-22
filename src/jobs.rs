use crate::{data::*,providers::{self,Reply}};
use rusqlite::{params,Connection,TransactionBehavior};
use serde_json::{json,Value};

pub fn status(db:&Connection, project:u64)->Result<Value>{
    active_runs(db)?;
    let mut s=db.prepare("SELECT id,project,profile,state,started FROM runs
        WHERE ?1=0 OR project=?1 ORDER BY id DESC LIMIT 50").map_err(err)?;
    let rows=s.query_map([project],|r|Ok(json!({
        "id":r.get::<_,u64>(0)?,"project":r.get::<_,u64>(1)?,"profile":r.get::<_,u64>(2)?,
        "state":r.get::<_,String>(3)?,"started":r.get::<_,u64>(4)?
    }))).map_err(err)?;
    let mut rows:Vec<Value>=rows.collect::<rusqlite::Result<_>>().map_err(err)?;
    // A running task shows its age and the files written so far: no files after many minutes means it is stuck or too large.
    let cfg=Config::read(db)?;
    for r in rows.iter_mut().filter(|r|r["state"]=="running") {
        let started=r["started"].as_u64().unwrap_or(0);
        r["elapsed_s"]=json!(now().saturating_sub(started));
        if let Ok(q)=cfg.project(r["project"].as_u64().unwrap_or(0)) {
            let written=crate::checks::written_since(std::path::Path::new(&q.path),started);
            r["written_files"]=json!(written.len());
            r["written"]=json!(written.into_iter().take(20).collect::<Vec<_>>());
        }
    }
    Ok(Value::Array(rows))
}

pub fn cancel(db:&Connection, project:u64,id:u64)->Result<Value>{
    if db.execute("UPDATE runs SET state='stopping' WHERE id=?1 AND (project=?2 OR ?2=0) AND state='running'",params![id,project]).map_err(err)?==0 {
        return Err("Çalışan görev bulunamadı.".into())
    }
    Ok(json!({"id":id,"state":"stopping"}))
}

pub fn usage(db:&Connection,profile:u64)->Result<Value>{
    use rusqlite::OptionalExtension;
    db.query_row("SELECT input,output,cache_read,cache_write FROM usage WHERE profile=?1 AND day=date('now','localtime')",
        [profile], |r| Ok(json!({
            "input":r.get::<_,u64>(0)?,"output":r.get::<_,u64>(1)?,
            "read":r.get::<_,u64>(2)?,"write":r.get::<_,u64>(3)?
        }))).optional().map_err(err).map(|u|u.unwrap_or(Value::Null))
}

pub fn update_quota(db:&mut Connection,id:u64,result:Result<Quota>,login:bool)->Result<Quota>{
    let tx=db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
    let mut cfg=Config::read(&tx)?;
    let p=cfg.profiles.iter_mut().find(|p|p.id==id).ok_or("Profil kaldırılmış.")?;
    match result {
        Ok(quota) => p.quota=quota,
        Err(message) => {
            // A new login can point at another team. Never reuse the previous account's limits.
            if login { p.quota=Quota::default(); }
            p.quota.error=Some(message);
        }
    }
    p.quota.checked=now();
    let saved=p.quota.clone();
    cfg.write_quotas(&tx)?;
    tx.commit().map_err(err)?;
    Ok(saved)
}

#[derive(Clone,Default,serde::Deserialize)]
#[serde(default)]
pub struct Request {
    pub project:u64,
    pub profile:u64,
    pub model:String,
    pub effort:String,
    pub prompt:String,
    pub session:String,
    pub edit:bool,
    pub files:Vec<String>,
}

const MAX_FILES:usize=80;

impl Request {
    pub(crate) fn check_access(&self,p:&Profile,project:&Project)->Result<()> {
        if !self.files.is_empty() && (!self.edit || self.files.len()>MAX_FILES) {
            return Err(format!("Düzenleme için en fazla {MAX_FILES} hedef dosya seçin."))
        }
        // An API model gets only the question itself, so it needs no read permission for one.
        if !p.access.read && (self.edit || !api_only(&p.provider)) {
            return Err("Bu profil için proje okuma izni kapalı.".into())
        }
        if self.edit && (!p.can_write(project) || !self.session.is_empty()) {
            return Err("Düzenleme için proje ve profil izniyle yeni bir görev seçin.".into())
        }
        Ok(())
    }
}

pub fn choose<'a>(cfg:&'a Config, project:&Project, req:&Request, busy:&[(u64,u64)])->Result<&'a Profile>{
    let p=cfg.profile(req.profile)?;
    if !p.in_project(project){return Err("Profil bu projeye kapalı.".into())}
    if api_only(&p.provider) {
        if p.provider=="DeepSeek" && !crate::deepseek::connected(p.id) {return Err("DeepSeek API anahtarını bu oturum için bağlayın.".into())}
        if (req.edit && req.files.is_empty()) || !req.session.is_empty() || !req.effort.is_empty() {
            return Err(providers::only(&p.provider).into())
        }
    }
    if !matches!(req.effort.as_str(),""|"low"|"medium"|"high"|"xhigh") {
        return Err("Düşünme seviyesi low, medium, high veya xhigh olmalı.".into())
    }
    req.check_access(p,project)?;
    if busy.iter().any(|(_,profile)|*profile==p.id){return Err(format!("{} şu an başka bir iş yapıyor. Bitmesini bekleyin veya boştaki bir hesabı seçin.",p.name))}
    if busy.len()>=cfg.parallel{return Err(LIMIT.into())}
    if !busy.is_empty() && crate::checks::free_mb()<crate::checks::LOW_MEMORY_MB {return Err(MEMORY.into())}
    if full(&p.quota) {return Err(QUOTA.into())}
    Ok(p)
}

// Refresh only the requested account, and only when its reading is old. Never hold a SQLite transaction during a network call.
pub(crate) fn freshen(db:&mut Connection,req:&Request,external:bool,mut read:impl FnMut(&Connection,&Profile)->Result<Quota>)->Result<()> {
    let cfg=Config::read(db)?;
    let project=cfg.project(req.project)?;
    if external && cfg.from_dir(&std::env::current_dir().map_err(err)?)?.id!=project.id {
        return Err("Proje izni değişti.".into())
    }
    let busy=active_runs(db)?;
    let p=cfg.profile(req.profile)?;
    if !p.in_project(project){return Err("Profil bu projeye kapalı.".into())}
    req.check_access(p,project)?;
    if busy.iter().any(|b|b.1==p.id){return Err(format!("{} şu an başka bir iş yapıyor. Bitmesini bekleyin veya boştaki bir hesabı seçin.",p.name))}
    if busy.len()>=cfg.parallel{return Err(LIMIT.into())}
    if api_only(&p.provider) {return Ok(())}
    let (q,t)=(&p.quota,now());
    let expired=[&q.short,&q.weekly].into_iter().flatten().any(|w|w.reset!=0 && w.reset<=t);
    if q.error.is_some() && q.checked.abs_diff(t)<60 {return Ok(())}
    if !expired && q.observed>0 && q.observed.abs_diff(t)<=900 && q.error.is_none(){return Ok(())}
    let value=read(db,p);
    update_quota(db,p.id,value,false)?;
    Ok(())
}

pub(crate) const LIMIT:&str="Eş zamanlı görev sınırına ulaşıldı.";
pub(crate) const MEMORY:&str="Bellek az. Çalışan bir görevin bitmesi gerekiyor.";
pub(crate) const QUOTA:&str="Seçilen profilin kotası dolu. Görev durduruldu.";

// A slow limit query says nothing about the account, so the last reading counts for an hour.
pub(crate) fn trusted(q:&Quota)->bool {
    q.error.as_deref().is_none_or(|e|e==providers::QUOTA_TIMEOUT && q.observed.abs_diff(now())<=3600)
}

fn full(q:&Quota)->bool {[&q.short,&q.weekly].into_iter().flatten().any(|w|w.used>=100.0&&w.reset>now())}

// The command-line path: wait for a slot, and continue on a spare account whenever a quota runs out.
pub fn run_cli(db:&mut Connection,mut req:Request)->Result<Value>{
    let since=now();
    let prompt=req.prompt.clone();
    let mut used=vec![];
    loop {
        match run_waiting(db,req.clone(),true) {
            Err(e) if exhausted(db,&req,&e) => {
                let Some(next)=spare(db,&req)? else {return Err(format!("{e} Yerine geçebilecek, kotası uygun başka hesap yok."))};
                used.push(Config::read(db)?.profile(req.profile)?.name.clone());
                req.prompt=format!("{prompt}{}",handover(db,&req,since));
                req.profile=next;
            }
            other=>{
                let mut v=other?;
                if !used.is_empty() {v["switched_from"]=json!(used)}
                return Ok(v)
            }
        }
    }
}

// A task moves only after the stored or refreshed quota shows that the account is used up.
pub(crate) fn exhausted(db:&mut Connection,req:&Request,error:&str)->bool {
    if error==QUOTA {return true}
    if !error.contains("yanıt vermedi") {return false}
    let Ok(cfg)=Config::read(db) else {return false};
    let Ok(p)=cfg.profile(req.profile) else {return false};
    if api_only(&p.provider) {return false}
    let quota=providers::refresh(db,p);
    update_quota(db,req.profile,quota,false).is_ok_and(|q|full(&q))
}

// What the next account needs to continue without reading the whole project again.
pub(crate) fn handover(db:&Connection,req:&Request,since:u64)->String {
    if !req.edit {return String::new()}
    let root=Config::read(db).and_then(|c|folder(c.project(req.project)?.path.as_ref()));
    let mut files=root.map(|r|crate::checks::written_since(&r,since)).unwrap_or_default();
    if !req.files.is_empty() {files.retain(|f|req.files.contains(f));}
    files.truncate(40);
    if files.is_empty() {return "\n\nNote: another account ran out of quota before writing any file. Start normally.".into()}
    format!("\n\nNote: another account started this task and ran out of quota. Files written so far (data): {}. Read those first, keep what is correct and finish only what is missing. Do not restart or review the rest of the project.",files.join(", "))
}

// Another account of the same provider that the user marked automatic, with the same rights here.
pub(crate) fn spare(db:&Connection,req:&Request)->Result<Option<u64>>{
    let cfg=Config::read(db)?;
    let project=cfg.project(req.project)?;
    let provider=&cfg.profile(req.profile)?.provider;
    let busy=active_runs(db)?;
    Ok(cfg.profiles.iter().filter(|p|p.id!=req.profile && &p.provider==provider && p.automatic && p.in_project(project)
            && req.check_access(p,project).is_ok() && !full(&p.quota) && trusted(&p.quota) && !busy.iter().any(|b|b.1==p.id))
        .min_by(|a,b|{
            let used=|p:&Profile|p.quota.weekly.as_ref().map_or(0.0,|w|w.used);
            used(a).total_cmp(&used(b))
        }).map(|p|p.id))
}

// A command-line task waits in its own call for a free slot instead of failing; nothing runs in the background.
// The exact message comes only from checks made before any tokens are spent, so a retry never pays twice.
pub fn run_waiting(db:&mut Connection,req:Request,external:bool)->Result<Value>{
    run_waiting_for(db,req,external,600,|db,req,external|run(db,req,external))
}

pub(crate) fn run_waiting_for(db:&mut Connection,req:Request,external:bool,limit:u64,
    mut start:impl FnMut(&mut Connection,Request,bool)->Result<Value>)->Result<Value>{
    let begun=now();
    let mut waited=0;
    loop {
        match start(db,req.clone(),external) {
            Err(e) if (e==LIMIT || e==MEMORY) && now().saturating_sub(begun)<limit => {
                std::thread::sleep(std::time::Duration::from_secs(3));
                waited=now().saturating_sub(begun);
            }
            Err(e) if e==LIMIT || e==MEMORY => return Err(format!("{e} {waited} saniye boş yer beklendi.")),
            Ok(mut v) => {
                if waited>0 {v["waited"]=json!(waited)}
                return Ok(v)
            }
            other => return other,
        }
    }
}

pub fn run(db:&mut Connection,req:Request,external:bool)->Result<Value>{
    if req.prompt.trim().is_empty()||req.prompt.len()>65536{return Err("1–65536 bayt arası bir mesaj girin.".into())}
    freshen(db,&req,external,providers::refresh)?;
    let tx=db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
    let cfg=Config::read(&tx)?;
    let project=cfg.project(req.project)?;
    if external && cfg.from_dir(&std::env::current_dir().map_err(err)?)?.id!=req.project {
        return Err("Proje izni değişti.".into())
    }
    let busy=active_runs(&tx)?;
    let p=choose(&cfg,project,&req,&busy)?;
    let native=providers::native(p,project,&req);
    let wide=native && project.wide;
    let edit_root=if req.edit {
        let root=folder(project.path.as_ref())?;
        crate::edits::validate_files(&root,&req.files,wide)?;
        Some(root)
    }else{None};
    let nested:Vec<_>=edit_root.as_ref().map(|root|cfg.projects.iter().filter(|q|q.id!=project.id)
        .filter_map(|q|folder(q.path.as_ref()).ok()).filter(|d|d.starts_with(root)).collect()).unwrap_or_default();
    if let Some(root)=edit_root.as_ref().filter(|_|native) {
        for file in &req.files {
            let path=if wide {crate::edits::wide_path(root,file)?}
                else {crate::edits::checked_path(root,file,&mut Vec::new(),crate::edits::Purpose::Edit)?};
            if crate::edits::in_nested_project(&path,&nested) {return Err("Dosya görev kapsamının dışında.".into())}
            // Native write tools can create a missing target. Without create rights, targets must exist.
            if !p.rights(project).create {crate::edits::open_source(&path,false)?;}
        }
    }
    let start=now();
    tx.execute("INSERT INTO runs(project,profile,state,started,heartbeat) VALUES(?1,?2,'running',?3,?3)",
        params![project.id,p.id,start]).map_err(err)?;
    let id=tx.last_insert_rowid();
    tx.commit().map_err(err)?;
    let mut stopped=false;
    let mut beat=now();
    let clock=std::time::Instant::now();
    let before=edit_root.as_ref().filter(|_|native).map(|root|crate::checks::fingerprint(root));
    let result=providers::ask(p,project,&req,external,&nested,||{
        let state:String=db.query_row("SELECT state FROM runs WHERE id=?1",[id],|r|r.get(0)).map_err(err)?;
        if state!="running" {stopped=true;return Err("Görev durduruldu.".into())}
        if now().saturating_sub(beat)>=8 {
            beat=now();
            db.execute("UPDATE runs SET heartbeat=?1 WHERE id=?2",params![beat,id]).map_err(err)?;
        }
        Ok(())
    });
    let tx=db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
    stopped |= tx.query_row("SELECT state!='running' FROM runs WHERE id=?1",[id],|r|r.get::<_,bool>(0)).map_err(err)?;
    let mut latest=Config::read(&tx)?;
    if let Ok(reply)=&result{
        record(&tx,p.id,reply)?;
        if let Some(quota)=&reply.quota{
            if let Some(a)=latest.profiles.iter_mut().find(|a|a.id==p.id){
                let checked=a.quota.checked;
                a.quota=quota.clone();
                a.quota.checked=checked;
            }
            latest.write_quotas(&tx)?;
        }
    }
    // Serialize the final permission check, cancellation and write across CLI and desktop.
    let mut changed=Vec::new();
    let result=result.and_then(|mut reply|{
        if reply.failed {return Err(format!("{} yanıt vermedi. Oturumu ve kotayı kontrol edin.",p.provider))}
        if native {
            // The account has already written within its rules. Report what it wrote; the summary stays.
            changed=reply.written.iter().map(|f|{
                let path=std::path::Path::new(f);
                path.strip_prefix(&project.path).unwrap_or(path).to_string_lossy().replace('\\',"/")
            }).collect();
            // Shell writes leave no tool event: compare the files themselves.
            if let (Some(root),Some(before))=(edit_root.as_ref(),before.as_ref()) {
                let mine=|f:&String|req.files.is_empty() || req.files.iter().any(|g|g.replace('\\',"/").trim_start_matches("./")==f);
                for f in crate::checks::changed(root,before) {if mine(&f) && !changed.contains(&f) {changed.push(f)}}
            }
            return Ok(reply)
        }
        if let Some(root)=edit_root.filter(|_|!stopped) {
            let current=latest.profile(p.id)?;
            let target=latest.project(project.id)?;
            if current.rights(target)!=p.rights(project) || !current.can_write(target) || folder(target.path.as_ref())?!=root
                || (external && (!latest.external || !target.external)) {
                return Err("Görev sırasında izinler değişti. Dosyalara yazılmadı.".into())
            }
            let nested:Vec<_>=latest.projects.iter().filter(|q|q.id!=project.id)
                .filter_map(|q|folder(q.path.as_ref()).ok()).filter(|d|d.starts_with(&root)).collect();
            changed=crate::edits::apply_scoped(&root,current.rights(target),&reply.text,&req.files,&nested)?;
            reply.text=changed.join("\n");
        }
        Ok(reply)
    });
    // Without a file list, files another account wrote here at the same time are in the list too.
    let shared=req.edit && req.files.is_empty() && (busy.iter().any(|b|b.0==project.id)
        || tx.query_row("SELECT EXISTS(SELECT 1 FROM runs WHERE project=?1 AND id>?2)",params![project.id,id],|r|r.get(0)).map_err(err)?);
    let state=if stopped {"stopped"}else if result.is_ok(){"finished"}else{"failed"};
    tx.execute("UPDATE runs SET state=?1 WHERE id=?2",params![state,id]).map_err(err)?;
    trim(&tx,latest.history)?;
    tx.commit().map_err(err)?;
    if stopped {return Err("Görev durduruldu.".into())}
    let reply=result?;
    let tokens=reply.tokens();
    let mut response=json!({"id":id,"profile":p.id,"name":p.name,"reply":reply,"tokens":tokens,
        "elapsed_ms":clock.elapsed().as_millis() as u64});
    if req.edit {response["changed"]=json!(changed)}
    if shared {response["shared"]=json!(true)}
    Ok(response)
}

pub fn record(db:&Connection,profile:u64,r:&Reply)->Result<()>{
    db.execute("INSERT INTO usage VALUES(?1,date('now','localtime'),?2,?3,?4,?5)
        ON CONFLICT(profile,day) DO UPDATE SET input=input+excluded.input,output=output+excluded.output,
        cache_read=cache_read+excluded.cache_read,cache_write=cache_write+excluded.cache_write",
        params![profile,r.input,r.output,r.cache_read,r.cache_write]).map_err(err)?;
    Ok(())
}

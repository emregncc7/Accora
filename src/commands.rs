use crate::{data::*,jobs::{self,Request},providers};
use serde_json::{json,Value};
use std::{collections::BTreeMap,env,fs,path::Path,process::Command,os::windows::process::CommandExt,io::Read};

pub const HELP:&str="Accora · hesaplarını bu klasörde kullan
  accora profiles                   Hesaplar, limitleri, boşta olup olmadıkları ve seçilebilir modeller
  accora edit <profil> <görev>      Hesap görevi yapar ve dosyaları yazar
  accora run <profil> <soru>        Hesap projeyi okur ve yanıtlar, hiçbir şey yazmaz
  accora status                     Bu projedeki son işler, süreleri ve yazılan dosyalar
  accora stop <no>                  Çalışan işi durdur
  accora accounts                   Kullanıcıya bu projenin hesaplarını ve yetkilerini seçtiği pencereyi açar
  accora refresh <profil>           Hesabın limitini şimdi sorgula
Görev yerine - yazarsan metin standart girdiden okunur.
edit ve run için seçenekler
  --model <model>                   Seçilmezse hesabın varsayılan modeli
  --effort low|medium|high|xhigh    Düşünme seviyesi
  --wait <dakika>                   Hesap meşgulse boşalmasını bekler ve hemen başlar
  --file <yol>                      edit yalnız bu dosyalara yazar (tekrarlanabilir). LM Studio için zorunlu
Aynı anda birden çok hesap çalışabilir: her biri için ayrı komut gönder ve farklı dosyalar ver.
Komut iş bitince tek JSON sonuç yazar. Bellek azsa en fazla 10 dakika bekler.
İş yalnızca yazdığın profilde çalışır. Profil meşgulse veya kotası doluysa Accora bunu söyler, başka hesaba geçmez.
Klasör Accora'da yoksa ilk komut bir pencere açar; kullanıcı orada bu projede çalışacak hesapları ve yetkilerini seçer.";

const REMOVED:&str="Bu komut kaldırıldı; Accora artık işi bölmez ve yönetmez. İşi kendin böl ve hesaplara doğrudan ver: önce accora profiles, sonra accora edit <profil> <görev> veya accora run <profil> <soru>. Proje kaydı ilk komutta kendiliğinden sorulur.";

// Options may stand before or after the profile name; the rest is the task.
pub(crate) fn task_options<'a>(mut tail:&'a [String],req:&mut Request)->Result<&'a [String]>{
    while let [flag,value,rest @ ..]=tail {
        match flag.as_str(){
            "--file" if req.edit=>req.files.push(value.replace('\\',"/")),
            "--file"=>return Err("--file yalnızca edit ile kullanılır.".into()),
            "--model"=>req.model=value.clone(),
            "--effort"=>req.effort=value.clone(),
            "--wait"=>req.wait=value.parse().ok().filter(|m|(1..=480).contains(m)).ok_or("--wait dakika ister, en çok 480.")?,
            f if f.starts_with("--")=>return Err(format!("Bilinmeyen seçenek: {f}\n{HELP}")),
            _=>break,
        }
        tail=rest;
    }
    Ok(tail)
}

// Every extra line of a result is read again on each later turn of the calling agent.
pub(crate) fn brief(v:&Value)->Value{
    let r=&v["reply"];
    let mut out=json!({"profile":v["name"],"model":r["model"],"text":r["text"],"changed":v["changed"],
        "tokens":v["tokens"],"cached_tokens":r["cache_read"],
        "seconds":v["elapsed_ms"].as_u64().map(|n|n/1000),"waited_seconds":v["waited"]});
    if v["shared"]==true {out["note"]=json!("Bu sırada projede başka bir hesap da çalıştı; changed onun dosyalarını da içerebilir.")}
    if let Some(files)=v["changed"].as_array().filter(|f|f.len()>40) {
        out["changed_count"]=json!(files.len());
        out["changed"]=json!(files[..40]);
    }
    out.as_object_mut().unwrap().retain(|_,v|!v.is_null());
    out
}

fn profiles(project:&Project,cfg:&Config,busy:&[(u64,u64)])->Value{
    let t=now();
    let mut models=BTreeMap::<&str,Vec<String>>::new();
    let mut rows=vec![];
    for p in cfg.profiles.iter().filter(|p|p.in_project(project)) {
        for m in providers::model_menu(p) {
            let list=models.entry(&p.provider).or_default();
            if !list.contains(&m) {list.push(m)}
        }
        let mut row=json!({"name":p.name,"provider":p.provider,"can_write":p.can_write(project),"busy":busy.iter().any(|b|b.1==p.id)});
        for (key,w) in [("5h",&p.quota.short),("week",&p.quota.weekly)] {
            let Some(w)=w else{continue};
            // A window that has reset since the last reading is empty again.
            let over=w.reset!=0 && w.reset<=t;
            row[format!("used_{key}")]=json!(if over {0.0}else{(w.used*10.0).round()/10.0});
            if !over && w.reset!=0 {row[format!("resets_{key}_min")]=json!((w.reset-t)/60);}
        }
        if p.quota.observed>0 {row["measured_min_ago"]=json!(t.saturating_sub(p.quota.observed)/60);}
        if let Some(e)=&p.quota.error {row["quota_error"]=json!(e);}
        rows.push(row);
    }
    json!({"project":project.name,"profiles":rows,"models":models})
}

pub fn cli(args:&[String])->Result<Value>{
    let known=match args[0].as_str(){
        "profiles"|"usage"|"status"|"accounts"=>args.len()==1,
        "stop"|"refresh"=>args.len()==2,
        "run"|"edit"=>args.len()>=3,
        "do"|"team"|"manage"|"role"|"ask"|"quick"|"task"|"report"|"stop-team"|"models"|"project"|"--text"=>return Err(REMOVED.into()),
        _=>false,
    };
    if !known {return Err(HELP.into())}
    // Accounts at work can read the same note; a task must not hand itself on.
    if env::var_os(providers::IN_TASK).is_some() {return Err("Bu görev zaten Accora üzerinden sana verildi. Kendin yap.".into())}
    let mut db=open()?;
    let dir=env::current_dir().map_err(err)?;
    let mut cfg=Config::read(&db)?;
    if cfg.from_dir(&dir).is_err() {cfg=crate::registration::ask(&mut db,&dir)?;}
    else if args[0]=="accounts" {cfg=crate::registration::change(&mut db,&dir)?;}
    let project=cfg.from_dir(&dir)?;
    let find=|name:&str|cfg.profiles.iter().find(|p|p.in_project(project) && same(&p.name,name))
        .ok_or_else(||format!("Bu projede \"{name}\" adında bir profil yok veya kullanıcı ona izin vermedi. İzinliler için: accora profiles. Kullanıcı eklemek isterse: accora accounts"));
    match args[0].as_str(){
        "run"|"edit"=>{
            let mut req=Request{project:project.id,edit:args[0]=="edit",..Default::default()};
            let tail=task_options(&args[1..],&mut req)?;
            let Some((name,tail))=tail.split_first() else {return Err(HELP.into())};
            req.profile=find(name)?.id;
            let tail=task_options(tail,&mut req)?;
            req.prompt=tail.join(" ");
            if req.prompt=="-"{
                req.prompt.clear();
                std::io::stdin().take(65537).read_to_string(&mut req.prompt).map_err(err)?;
            }
            jobs::run_cli(&mut db,req).map(|v|brief(&v))
        }
        "refresh"=>{
            let p=find(&args[1])?;
            if active_runs(&db)?.iter().any(|(_,id)|*id==p.id){return Err("Profil şu an çalışıyor.".into())}
            let quota=providers::refresh(&db,p);
            let saved=jobs::update_quota(&mut db,p.id,quota,false)?;
            if let Some(message)=saved.error {return Err(message)}
            Ok(json!({"name":p.name,"quota":saved}))
        }
        "status"=>{
            let mut rows=jobs::status(&db,project.id)?;
            for r in rows.as_array_mut().into_iter().flatten() {
                let name=r["profile"].as_u64().and_then(|id|cfg.profile(id).ok()).map(|p|p.name.clone());
                r["profile"]=json!(name);
                r.as_object_mut().unwrap().remove("project");
            }
            if let Some(list)=rows.as_array_mut() {list.truncate(10);}
            Ok(rows)
        }
        "stop"=>jobs::cancel(&db,project.id,args[1].parse().map_err(err)?),
        _=>{let busy=active_runs(&db)?;Ok(profiles(project,&cfg,&busy))}
    }
}

pub(crate) fn snapshot(db:&rusqlite::Connection)->Result<Value>{
    let cfg=Config::read(db)?;
    let mut counts=json!({});
    let mut tools=json!({});
    for a in &cfg.profiles{counts[a.id.to_string()]=jobs::usage(db,a.id)?;}
    for key in ["Codex","Claude","Gemini","Git"]{tools[key]=json!(providers::binary(key).is_some());}
    Ok(json!({"deepseek":crate::deepseek::balances(&cfg),"config":cfg,"tools":tools,"counts":counts,
              "runs":jobs::status(db,0)?,"known":crate::skill::known()}))
}

pub fn new_folder(parent:&str,name:&str,url:Option<&str>)->Result<String>{
    let base=folder(Path::new(parent))?;
    if name.trim().is_empty() || name=="." || name==".." || name.ends_with(['.',' ']) ||
        name.chars().any(|c| c.is_control()||r#"\/:*?"<>|"#.contains(c)){
        return Err("Yeni klasör için tek ve geçerli bir ad girin.".into());
    }
    let target=base.join(name);
    if target.symlink_metadata().is_ok(){return Err("Bu klasör zaten var. Mevcut projeyi açın.".into())}
    if let Some(remote)=url{
        if !remote.starts_with("https://")||remote.contains(['@','?','#','\\'])||remote.chars().any(char::is_whitespace) {
            return Err("Kimlik bilgisi içermeyen bir HTTPS depo adresi girin.".into());
        }
        let git=providers::binary("Git").ok_or("Git bulunamadı.")?;
        let result=Command::new(git).current_dir(&base).env("GIT_TERMINAL_PROMPT","0")
            .args(["-c","credential.interactive=never","-c","protocol.allow=never","-c","protocol.https.allow=always",
                   "clone","--depth","1","--single-branch","--",remote,name])
            .creation_flags(providers::HIDDEN).output().map_err(err)?;
        if !result.status.success(){return Err("Depo alınamadı. Adresi ve erişim izninizi kontrol edin.".into())}
    }else{fs::create_dir(&target).map_err(err)?}
    Path::new(parent).join(name).into_os_string().into_string().map_err(|_|"Geçersiz klasör yolu.".into())
}

pub fn dispatch(action:&str,data:Value)->Result<Value>{
    if action=="art" {return Ok(json!(include_str!("../ui/knight.txt")))}
    let mut db=open()?;
    let id=data["id"].as_u64().unwrap_or(0);
    match action {
        "load"=>snapshot(&db),
        "deep-connect"|"deep-balance"|"deep-disconnect"=>{
            let cfg=Config::read(&db)?;
            crate::deepseek::session(cfg.profile(id)?,action,&data)?;
            snapshot(&db)
        }
        "save"=>{
            let cfg:Config=serde_json::from_value(data).map_err(err)?;
            cfg.save(&mut db)?;
            snapshot(&db)
        }
        "pick"=>Ok(json!(providers::powershell(
            r#"[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
               Add-Type -AssemblyName System.Windows.Forms
               $picker=New-Object System.Windows.Forms.FolderBrowserDialog
               $picker.ShowNewFolderButton=$false
               if($picker.ShowDialog() -eq 'OK'){$picker.SelectedPath}
               $picker.Dispose()"#)?)),
        "folder"=>Ok(json!(new_folder(data["path"].as_str().unwrap_or(""),data["name"].as_str().unwrap_or(""),data["url"].as_str())?)),
        "terminal"=>{
            let cfg=Config::read(&db)?;
            let project=cfg.project(data["project"].as_u64().ok_or("Proje seçin.")?)?;
            providers::interactive(cfg.profile(id)?,Some(project),data["model"].as_str().unwrap_or(""))?;
            Ok(Value::Null)
        }
        "login"|"refresh"=>{
            let cfg=Config::read(&db)?;
            let p=cfg.profile(id)?;
            let login=action=="login";
            if login {
                if active_runs(&db)?.iter().any(|(_,a)|*a==id) {
                    return Err("Oturumu değiştirmeden önce bu profilin görevini bitirin.".into());
                }
                providers::interactive(p,None,"")?;
            }
            let quota=providers::refresh(&db,p);
            jobs::update_quota(&mut db,id,quota,login)?;
            snapshot(&db)
        }
        "run"=>jobs::run(&mut db,serde_json::from_value(data).map_err(err)?,false),
        // One switch for the user: other apps may run Accora here, and know how to.
        "introduce"=>{
            let on=data["on"]==true;
            crate::skill::set(on)?;
            let mut cfg=Config::read(&db)?;
            cfg.external=on;
            cfg.save(&mut db)?;
            snapshot(&db)
        }
        "stop"=>jobs::cancel(&db,0,id),
        "status"=>jobs::status(&db,0),
        _=>Err("Desteklenmeyen işlem.".into())
    }
}

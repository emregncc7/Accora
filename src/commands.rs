use crate::{data::*,jobs::{self,Request},providers};
use serde_json::{json,Value};
use std::{env,fs,path::Path,process::Command,os::windows::process::CommandExt,io::Read};

pub const HELP:&str="Accora · yerel proje komutları
  accora project check|add [--edit] [--create] [--profile <ad>]... [--approved-only]
    Çalışma klasörünü kontrol et veya onayla ekle. Varsayılan salt okunur.
  accora profiles             Bu projede izinli profiller
  accora usage                Saklanan kotalar ve bugünkü tokenlar
  accora refresh <profil>     Seçilen profilin kotasını yenile
  accora models [profil]      Profillerin seçilebilir modelleri (task new --model için)
  accora run <profil> <mesaj> Salt okunur tek görev
  accora quick <profil> <mesaj> Claude, Gemini veya LM Studio ile tek soru
  accora ask <profil> <mesaj> Basit tamsayı işlemini yerelde çöz, diğer soruları quick ile ilet
  accora manage [--project] <Claude> <profil> <mesaj> Hafif yönetici, varsayılan dosyasız
  Profil adından önce eklenebilen seçenekler
    --scope auto|economy|deep|manual  manage --project için varsayılan otomatik\n    --effort low|medium|high  Gemini düşünme seviyesi
    --budget <token>          Ön kontrol ve bildirilen adımlarda durdurma
    --full-context            Tek görevde sağlayıcının standart talimatlarını kullan
    --file src/a.ts           Yazmayı bu göreli dosyayla sınırla (tekrarlanabilir)
    --focus src/a.py:run,2-8 Seçili kodla araçsız inceleme (run veya manage --project)
  accora --text quick <profil> <mesaj> Yalnızca yanıtı döndür (run, role, ask, manage için de geçerli)
  accora edit <profil> <mesaj> İzinli proje ve profille düzenleme (Claude, Gemini, Codex, LM Studio)
    Claude ve Gemini kendi araçlarıyla yazar, yalnız projenin test komutunu çalıştırabilir.
    Gemini için hedefleri her zaman, Claude için yeni dosya izni kapalıysa --file ile verin.
    LM Studio bu bilgisayarda yüklü modeli kullanır: araçsız, ücretsiz, yavaş. Yalnız quick ve
    --file listeli edit. Ekipte yalnız kendi dosyasını görür: --worker ile veya --auto ile katılır,
    yönetici veya denetçi olamaz. Model önce LM Studio'da yüklenmeli.
  accora manage --edit <Claude> <profil> <mesaj> Yönetici yönlendirir, yalnız çalışan yazar
  accora do <mesaj>           Önerilen yol: hedefi ver; bölmeyi, profilleri, modelleri ve adımları Accora seçer
  accora team [--edit] [--budget N] [--full-context] --all <yönetici> <mesaj>
    --auto                    Yönetici uygun adaylardan en küçük ekibi seçer
    --file <yol>              İzinli yazma hedefi, her dosya için tekrarla
    --retry-failed            Yalnız uygulanamayan düzenlemeyi bir kez yeniden dene
    --all yerine her çalışan için --worker <profil> kullanılabilir
  accora task guide           Yönetici kuralları
  accora task list | show <no> Görevler, son kapananlar ve proje hafızası
  accora task new [--criterion <metin>]... --file <yol>... [--model M] [--effort low|medium|high] <başlık> <görev>
  accora task run <no> <profil>     Görevi profile ver; dosyaları görev kapanana kadar onundur
  accora task verify <no> <profil>  Farklı profille kanıtlı denetim, geçerse görev kapanır
  accora task set <no> <durum> [kaldığı yer]  Durum etiketi, task release <no> sahipliği bırakır
  accora task note [metin]    Kısa proje hafızasını göster veya baştan yaz
    Görevler ve hafıza Accora veritabanında tutulur, projeye dosya yazılmaz.
  accora report               Son ekip tüketimi
  accora stop-team <id>       Ekip ve bekleyen görevleri durdur
  accora role <rol> <mesaj>   Rolün sabit veya önerilen profili
  accora status               Bu projedeki son işler
  accora stop <id>            Bu projedeki görevi durdur
Mesaj yerine - ile standart girdiden okuyabilirsiniz.
Eş zamanlı sınır doluysa veya bellek azsa run, edit, task run ve task verify en fazla 10 dakika bekler.
edit ve task run bittikten sonra projenin test komutu çalışır; kalırsa aynı profile tek onarım turu verilir.
Test işten önce de kalıyorsa onarım yapılmaz; sonuçta test.broken_before görünür.
Yarıda kalan do işi aynı hedefle yeniden gönderilince plan ve biten adımlar korunur.
Geniş yetkili projede test komutu boşsa do komutu planlayıcıya buldurur ve geçince kaydeder.
Kota dolarsa iş, aynı sağlayıcının otomatik işaretli başka bir hesabıyla, yazılan dosyaların listesi verilerek devam eder (task run hariç).
do planlayıcısı hata verirse planı başka bir hesap yapar. do kısa bir özet döndürür; new_tokens önbellekten okunmayan kısımdır.
Bir yönetici ajan Accora'yı çağırıyorsa tek komut gönderip sonucu beklesin; status ile sürekli sorgulamasın.
status çalışan iş için geçen süreyi (elapsed_s) ve o ana kadar yazılan dosyaları (written_files) gösterir.
Komutları izin verilen proje klasöründen çalıştırın. Ağ çağrısı yalnızca görev gönderirken yapılır.";

pub(crate) fn task_options<'a>(mut tail:&'a [String],req:&mut Request)->Result<&'a [String]>{
    while let [flag,value,rest @ ..]=tail {
        match flag.as_str(){
            "--full-context"=>{req.full_context=true;tail=&tail[1..];continue},
            "--scope"=>req.scope=value.clone(),
            "--file" if req.edit=>req.files.push(value.replace('\\',"/")),
            "--file"=>return Err("Dosya sınırı için edit veya manage --edit kullanın.".into()),
            "--focus"=>req.focus.push(value.clone()),
            "--effort"=>req.effort=value.clone(),
            "--budget"=>req.budget=value.parse::<u64>().ok().filter(|n|*n>0).ok_or("Bütçe pozitif bir tam sayı olmalı.")?,
            _=>break,
        }
        tail=rest;
    }
    Ok(tail)
}

// What the calling agent needs from a team, in one short answer: every extra line is read again on each of its turns.
pub(crate) fn brief(v:&Value,cfg:&Config)->Value{
    let name=|id:&Value|id.as_u64().and_then(|id|cfg.profile(id).ok()).map(|p|p.name.clone());
    let cut=|t:&Value,n:usize|t.as_str().map(|s|{let end=s.floor_char_boundary(n.min(s.len()));if end<s.len(){format!("{}…",&s[..end])}else{s.into()}});
    let new=|r:&Value|["input","output","cache_write"].iter().filter_map(|k|r[*k].as_u64()).sum::<u64>();
    let mut rows=Vec::new();
    for (i,r) in v["rows"].as_array().into_iter().flatten().enumerate() {
        if r["state"]=="unused" || (i>0 && r["state"]=="blocked" && r["task"].is_null()) {continue}
        let mut row=json!({"profile":name(&r["profile"]),"state":r["state"],"model_used":r["model_used"],"task":if i==0 {json!("plan")}else{json!(cut(&r["task"],240))},
            "minutes":r["elapsed_ms"].as_u64().map(|n|(n as f64/6000.0).round()/10.0),"new_tokens":new(r),"cached_tokens":r["cache_read"],
            "tests":r["tests"],"repair":r["repair"],"error":r["error"],"answer":cut(&r["answer"],700)});
        if r["plan_reused"]==true {row["reused"]=json!(true);}
        if r["switched_from"].is_number() {row["switched_from"]=json!(name(&r["switched_from"]));}
        if r["planner_from"].is_number() {row["switched_from"]=json!(name(&r["planner_from"]));}
        if let Some(files)=r["changed"].as_array() {
            row["changed"]=json!(files.iter().take(30).collect::<Vec<_>>());
            if files.len()>30 {row["changed_count"]=json!(files.len());}
        }
        if let Some(steps)=r["plan_steps"].as_array() {
            row["plan_steps"]=json!(steps.iter().map(|s|cut(s,120)).collect::<Vec<_>>());
            row["steps_done"]=json!(r["step"].as_u64().unwrap_or(0));
        }
        row.as_object_mut().unwrap().retain(|_,v|!v.is_null());
        rows.push(row);
    }
    let mut out=json!({"state":v["state"],"error":v["error"],"test":v["test"],"new_tokens":new(&v["total"]),"cached_tokens":v["total"]["cache_read"],"workers":rows});
    if v["resumable"]==true {out["next"]=json!("Plan ve biten adımlar saklandı. Aynı hedefi değiştirmeden yeniden gönderince kaldığı yerden sürer; hedef değişirse yeniden planlanır.");}
    out.as_object_mut().unwrap().retain(|_,v|!v.is_null());
    out
}

pub fn cli(args:&[String])->Result<Value>{
    let mut db=open()?;
    if args[0]=="project" {return crate::registration::cli(&mut db,&args[1..])}
    let cfg=Config::read(&db)?;
    let project=cfg.from_dir(&env::current_dir().map_err(err)?)?;
    let accessible=||cfg.profiles.iter().filter(|p|p.in_project(project));
    match args[0].as_str(){
        "profiles"|"usage"=>{
            let mut list=vec![];
            for p in accessible(){
                let mut row=json!({"name":p.name,"provider":p.provider,"automatic":p.automatic,"fast":p.fast,
                    "access":p.rights(project),"can_write":p.can_write(project)});
                if args[0]=="usage"{row["quota"]=json!(p.quota);row["today"]=jobs::usage(&db,p.id)?;}
                list.push(row)
            }
            Ok(json!({"project":project.name,"allow_edits":project.allow_edits,"profiles":list,"roles":project.roles.iter().map(|r|&r.name).collect::<Vec<_>>()}))
        }
        "task"=>{let project=project.clone();crate::tasks::cli(&mut db,&project,&args[1..])}
        "report" if args.len()==1=>crate::team::report(&db,project.id),
        "stop-team" if args.len()==2=>crate::team::stop(&db,project.id,args[1].parse().map_err(err)?),
        "team"=>{
            let mut t=crate::team::Team{project:project.id,..Default::default()};
            let mut all=false;
            let mut tail=&args[1..];
            let find=|name:&str|accessible().find(|p|same(&p.name,name)).map(|p|p.id).ok_or("Bu projede böyle bir profil yok.");
            while let [flag,rest @ ..]=tail {
                tail=match flag.as_str(){
                    "--edit"=>{t.edit=true;rest}
                    "--all"=>{all=true;rest}
                    "--auto"=>{t.auto=true;rest}
                    "--retry-failed"=>{t.retry_failed=true;rest}
                    "--file" if !rest.is_empty()=>{t.files.push(rest[0].replace('\\',"/"));&rest[1..]}
                    "--full-context"=>{t.full_context=true;rest}
                    "--worker" if !rest.is_empty()=>{t.workers.push(find(&rest[0])?);&rest[1..]}
                    "--budget" if !rest.is_empty()=>{
                        t.budget=rest[0].parse::<u64>().ok().filter(|v|*v>0).ok_or("Geçersiz bütçe.")?;
                        &rest[1..]
                    }
                    _=>break,
                }
            }
            if t.auto && all {return Err(HELP.into())}
            if t.auto && t.workers.is_empty(){all=true}
            if tail.len()<2 || all!=t.workers.is_empty() {return Err(HELP.into())}
            t.manager=find(&tail[0])?;
            // --all gives every worker a task, so a slow local model joins only when the manager may skip it.
            if all {t.workers=accessible().filter(|p|p.id!=t.manager && p.access.read &&
                (matches!(p.provider.as_str(),"Claude"|"Gemini"|"Codex") || (t.auto && p.provider=="LMStudio"))).map(|p|p.id).collect();}
            t.prompt=tail[1..].join(" ");
            if t.prompt=="-" {
                t.prompt.clear();
                std::io::stdin().take(49153).read_to_string(&mut t.prompt).map_err(err)?;
            }
            crate::team::run(&mut db,t,true)
        }
        // One entry for an agent: Accora picks the planner, the workers, the split, the steps and the models.
        "do" if args.len()>=2=>{
            // Wait here for a free slot, so the calling agent does not spend a turn on every retry.
            let begun=now();
            let busy=loop {
                let busy=active_runs(&db)?;
                let full=busy.len()>=cfg.parallel || (!busy.is_empty() && crate::checks::free_mb()<crate::checks::LOW_MEMORY_MB);
                if !full || now().saturating_sub(begun)>=600 {break busy}
                std::thread::sleep(std::time::Duration::from_secs(3));
            };
            let used=|p:&Profile|[&p.quota.short,&p.quota.weekly].iter().filter_map(|w|w.as_ref().map(|l|l.used)).fold(0.0,f64::max);
            let manager=accessible().filter(|p|matches!(p.provider.as_str(),"Claude"|"Codex"|"Gemini") && p.automatic && p.access.read && !busy.iter().any(|b|b.1==p.id))
                .min_by(|a,b|(a.provider!="Claude").cmp(&(b.provider!="Claude")).then(used(a).total_cmp(&used(b))))
                .ok_or("Bu projede boşta, otomatik işaretli bir Claude, Codex veya Gemini profili yok.")?.id;
            let mut t=crate::team::Team{project:project.id,manager,auto:true,edit:project.allow_edits,..Default::default()};
            t.workers=accessible().filter(|p|p.id!=manager && p.access.read &&
                matches!(p.provider.as_str(),"Claude"|"Gemini"|"Codex"|"LMStudio")).map(|p|p.id).collect();
            t.prompt=args[1..].join(" ");
            if t.prompt=="-" {
                t.prompt.clear();
                std::io::stdin().take(49153).read_to_string(&mut t.prompt).map_err(err)?;
            }
            // With one account there is nothing to divide: it does the whole job.
            if t.workers.is_empty() {
                return jobs::run_cli(&mut db,Request{project:t.project,profile:manager,edit:t.edit,prompt:t.prompt,..Default::default()})
            }
            Ok(brief(&crate::team::run(&mut db,t,true)?,&cfg))
        }
        "run"|"quick"|"ask"|"role"|"edit"|"manage" if args.len()>=3=>{
            let find=|name:&str|accessible().find(|p|same(&p.name,name)).map(|p|p.id).ok_or("Bu projede böyle bir profil yok.");
            let mut req=Request{project:project.id,edit:args[0]=="edit",quick:matches!(args[0].as_str(),"quick"|"ask"),..Default::default()};
            let mut tail=&args[1..];
            if args[0]=="manage"{
                req.edit=tail[0]=="--edit";
                req.quick=!req.edit && tail[0]!="--project";
                if !req.quick {tail=&tail[1..]}
            }
            tail=task_options(tail,&mut req)?;
            if tail.len()<2 {return Err(HELP.into())}
            if args[0]=="manage" {
                if tail.len()<3 {return Err(HELP.into())}
                req.manager=find(&tail[0])?;
                tail=&tail[1..];
            }
            if args[0]=="role"{req.role=tail[0].clone()}
            else{req.profile=find(&tail[0])?}
            req.prompt=tail[1..].join(" ");
            if req.prompt=="-"{
                req.prompt.clear();
                std::io::stdin().take(65537).read_to_string(&mut req.prompt).map_err(err)?;
            }
            if args[0]=="ask" {
                if let Some(text)=jobs::local_answer(&req.prompt) {
                    return Ok(json!({"local":true,"reply":{"text":text}}))
                }
            }
            jobs::run_cli(&mut db,req)
        }
        "models" if args.len()<=2=>{
            let mut list=vec![];
            for p in accessible().filter(|p|args.get(1).is_none_or(|n|same(&p.name,n))){
                list.push(json!({"name":p.name,"provider":p.provider,"models":providers::model_menu(p)}))
            }
            if list.is_empty(){return Err("Bu projede böyle bir profil yok.".into())}
            Ok(json!({"profiles":list,"note":"Boş liste: profilin varsayılan modeli kullanılır."}))
        }
        "refresh" if args.len()==2=>{
            let p=accessible().find(|p|same(&p.name,&args[1])).ok_or("Bu projede böyle bir profil yok.")?;
            if active_runs(&db)?.iter().any(|(_,id)|*id==p.id){return Err("Profil şu an çalışıyor.".into())}
            let quota=providers::refresh(&db,p);
            let saved=jobs::update_quota(&mut db,p.id,quota,false)?;
            if let Some(message)=saved.error {return Err(message)}
            Ok(json!({"name":p.name,"quota":saved}))
        }
        "status"=>jobs::status(&db,project.id),
        "stop" if args.len()==2=>jobs::cancel(&db,project.id,args[1].parse().map_err(err)?),
        _=>Err(HELP.into()),
    }
}

pub(crate) fn snapshot(db:&rusqlite::Connection)->Result<Value>{
    let cfg=Config::read(db)?;
    let mut counts=json!({});
    let mut suggestions=json!({});
    let mut tools=json!({});
    let busy=active_runs(db)?;
    for a in &cfg.profiles{counts[a.id.to_string()]=jobs::usage(db,a.id)?;}
    for key in ["Codex","Claude","Gemini","Git"]{
        tools[key]=json!(providers::binary(key).is_some());
        for proj in &cfg.projects {
            if let Some(p)=recommend(&cfg,proj.id,key,&busy,now()){
                suggestions[format!("{}:{}",proj.id,key)]=json!(p.id);
            }
        }
    }
    Ok(json!({"deepseek":crate::deepseek::balances(&cfg),"config":cfg,"tools":tools,"counts":counts,"suggestions":suggestions,
              "runs":jobs::status(db,0)?,"exe":env::current_exe().map_err(err)?}))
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
        "repositories"=>{
            let cfg=Config::read(&db)?;
            Ok(json!(crate::scope::repositories(Path::new(&cfg.project(id)?.path))?))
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
        "role-quotas"=>{
            let role=data["role"].as_str().ok_or("Rol bulunamadı.")?.to_string();
            if role.is_empty(){return Err("Rol bulunamadı.".into())}
            jobs::prepare_quotas(&mut db,&Request{project:id,role,..Default::default()},false,providers::refresh)?;
            snapshot(&db)
        }
        "team"=>crate::team::run(&mut db,serde_json::from_value(data).map_err(err)?,false),
        "report"=>crate::team::report(&db,id),
        "tasks"=>{Config::read(&db)?.project(id)?;crate::tasks::list(&db,id)}
        "note"=>{
            Config::read(&db)?.project(id)?;
            crate::tasks::set_note(&db,id,data["text"].as_str().unwrap_or(""))?;
            crate::tasks::list(&db,id)
        }
        "stop-team"=>crate::team::stop(&db,data["project"].as_u64().ok_or("Proje seçin.")?,data["id"].as_i64().ok_or("Ekip seçin.")?),
        "run"=>jobs::run(&mut db,serde_json::from_value(data).map_err(err)?,false),
        "stop"=>jobs::cancel(&db,0,id),
        "status"=>jobs::status(&db,0),
        _=>Err("Desteklenmeyen işlem.".into())
    }
}

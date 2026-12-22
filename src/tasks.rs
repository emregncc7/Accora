//! Tasks and project memory live in Accora's database, never as files in a project.
use crate::{data::*,jobs::{self,Request}};
use rusqlite::{params,Connection,OptionalExtension};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};

pub const DONE:&str="COMPLETED AND VERIFIED";
const STATES:[&str;7]=[DONE,"COMPLETED BUT UNVERIFIED","PARTIALLY COMPLETED","INCONCLUSIVE","BLOCKED","FAILED","NOT STARTED"];
// The levels every provider accepts for a single task.
const EFFORTS:[&str;3]=["low","medium","high"];

#[derive(Clone,Default,Serialize,Deserialize,Debug,PartialEq)]
#[serde(default)]
pub struct Criterion { pub text:String, pub done:bool, pub evidence:String }

#[derive(Clone,Default,Serialize,Debug)]
pub struct Task {
    pub id:u64, pub title:String, pub prompt:String, pub criteria:Vec<Criterion>, pub files:Vec<String>,
    pub owner:u64, pub verifier:u64, pub model:String, pub effort:String, pub state:String,
    pub progress:String, pub updated:u64,
}

fn row(r:&rusqlite::Row)->rusqlite::Result<Task>{
    let list=|i:usize|->rusqlite::Result<String>{r.get(i)};
    Ok(Task{id:r.get(0)?,title:r.get(1)?,prompt:r.get(2)?,
        criteria:serde_json::from_str(&list(3)?).unwrap_or_default(),files:serde_json::from_str(&list(4)?).unwrap_or_default(),
        owner:r.get(5)?,verifier:r.get(6)?,model:r.get(7)?,effort:r.get(8)?,state:r.get(9)?,progress:r.get(10)?,updated:r.get(11)?})
}
const COLUMNS:&str="id,title,prompt,criteria,files,owner,verifier,model,effort,state,progress,updated";

// "Where it was left" is rewritten each time, never appended: short and current.
fn left_off(text:&str)->String {
    text.lines().map(str::trim_end).filter(|l|!l.trim().is_empty()).take(15)
        .collect::<Vec<_>>().join("\n").chars().take(2000).collect()
}

pub fn get(db:&Connection,project:u64,id:u64)->Result<Task>{
    db.query_row(&format!("SELECT {COLUMNS} FROM tasks WHERE id=?1 AND project=?2"),params![id,project],row)
        .optional().map_err(err)?.ok_or_else(||"Görev bulunamadı.".into())
}

pub struct New { pub title:String, pub prompt:String, pub criteria:Vec<String>, pub files:Vec<String>, pub model:String, pub effort:String }

pub fn create(db:&Connection,project:&Project,t:New)->Result<u64>{
    if t.title.trim().is_empty() || t.title.len()>160 || t.title.contains(char::is_control) {return Err("1–160 karakterlik bir görev başlığı girin.".into())}
    if t.prompt.trim().is_empty() || t.prompt.len()>16384 {return Err("Görev metni 1–16384 bayt olmalı.".into())}
    if t.criteria.is_empty() || t.criteria.len()>12 || t.criteria.iter().any(|c|c.trim().is_empty()||c.len()>300) {
        return Err("1–12 kabul kriteri girin, her biri en çok 300 karakter.".into())
    }
    if t.files.is_empty() || t.files.len()>24 {return Err("Görevin yazacağı 1–24 dosyayı --file ile verin.".into())}
    crate::edits::validate_files(&folder(project.path.as_ref())?,&t.files,project.wide)?;
    if !t.effort.is_empty() && !EFFORTS.contains(&t.effort.as_str()) {return Err("Geçersiz effort.".into())}
    crate::providers::validate_model(&t.model)?;
    let criteria:Vec<Criterion>=t.criteria.iter().map(|c|Criterion{text:c.trim().into(),..Default::default()}).collect();
    db.execute("INSERT INTO tasks(project,title,prompt,criteria,files,owner,verifier,model,effort,state,progress,created,updated)
        VALUES(?1,?2,?3,?4,?5,0,0,?6,?7,'NOT STARTED','',?8,?8)",
        params![project.id,t.title.trim(),t.prompt,json!(criteria).to_string(),json!(t.files).to_string(),t.model,t.effort,now()]).map_err(err)?;
    let id=db.last_insert_rowid() as u64;
    // Keep the newest 200 closed tasks per project; active tasks always stay.
    db.execute("DELETE FROM tasks WHERE project=?1 AND state=?2 AND id NOT IN
        (SELECT id FROM tasks WHERE project=?1 AND state=?2 ORDER BY updated DESC LIMIT 200)",params![project.id,DONE]).map_err(err)?;
    Ok(id)
}

pub fn list(db:&Connection,project:u64)->Result<Value>{
    let mut s=db.prepare(&format!("SELECT {COLUMNS} FROM tasks WHERE project=?1 ORDER BY id")).map_err(err)?;
    let all:Vec<Task>=s.query_map([project],row).map_err(err)?.collect::<rusqlite::Result<_>>().map_err(err)?;
    let (done,active):(Vec<_>,Vec<_>)=all.into_iter().partition(|t|t.state==DONE);
    let recent:Vec<Value>=done.iter().rev().take(20).map(|t|json!({"id":t.id,"title":t.title,"state":t.state,"updated":t.updated})).collect();
    Ok(json!({"active":active,"done":recent,"note":note(db,project)?}))
}

pub fn note(db:&Connection,project:u64)->Result<String>{
    Ok(db.query_row("SELECT text FROM notes WHERE project=?1",[project],|r|r.get(0)).optional().map_err(err)?.unwrap_or_default())
}

// Project memory, the former CURRENT.md: one short text per project.
pub fn set_note(db:&Connection,project:u64,text:&str)->Result<()>{
    if text.len()>8000 || text.lines().count()>150 {return Err("Proje hafızası en çok 150 satır ve 8000 bayt olabilir.".into())}
    db.execute("INSERT INTO notes VALUES(?1,?2,?3) ON CONFLICT(project) DO UPDATE SET text=excluded.text,updated=excluded.updated",
        params![project,text.trim_end(),now()]).map_err(err)?;
    Ok(())
}

// The manager may label progress but only an independent check closes a task.
pub fn set(db:&Connection,project:u64,id:u64,state:&str,progress:Option<&str>)->Result<Task>{
    let t=get(db,project,id)?;
    if !STATES.contains(&state) || state==DONE {return Err("Durum: COMPLETED BUT UNVERIFIED, PARTIALLY COMPLETED, INCONCLUSIVE, BLOCKED, FAILED veya NOT STARTED. Kapatmak için task verify kullanın.".into())}
    let progress=progress.map(left_off).unwrap_or(t.progress);
    db.execute("UPDATE tasks SET state=?1,progress=?2,updated=?3 WHERE id=?4",params![state,progress,now(),id]).map_err(err)?;
    get(db,project,id)
}

pub fn release(db:&Connection,project:u64,id:u64)->Result<Task>{
    get(db,project,id)?;
    db.execute("UPDATE tasks SET owner=0,updated=?1 WHERE id=?2",params![now(),id]).map_err(err)?;
    get(db,project,id)
}

// Another active task's owner holds its files. Project-wide writes wait until no task is owned.
pub fn check_owner(db:&Connection,project:u64,files:&[String],profile:u64,task:u64)->Result<()>{
    let mut s=db.prepare(&format!("SELECT {COLUMNS} FROM tasks WHERE project=?1 AND state!=?2 AND owner!=0 AND owner!=?3 AND id!=?4")).map_err(err)?;
    let held:Vec<Task>=s.query_map(params![project,DONE,profile,task],row).map_err(err)?.collect::<rusqlite::Result<_>>().map_err(err)?;
    for t in &held {
        if files.is_empty() {return Err(format!("Projede #{} görevinin sahibi var. Hedef dosyaları --file ile verin.",t.id))}
        if let Some(f)=files.iter().find(|f|t.files.iter().any(|o|same(o,f))) {
            return Err(format!("{f} dosyası #{} görevinin sahibine ait.",t.id))
        }
    }
    Ok(())
}

fn context(db:&Connection,project:u64,t:&Task)->Result<String>{
    let mut text=format!("Task #{}: {}\n{}\nAcceptance criteria:\n",t.id,t.title,t.prompt);
    for (i,c) in t.criteria.iter().enumerate() {text.push_str(&format!("{}. {}\n",i+1,c.text));}
    if !t.progress.is_empty() {text.push_str(&format!("Where the previous worker left off:\n{}\n",t.progress));}
    let memory=note(db,project)?;
    if !memory.is_empty() {text.push_str(&format!("Project memory:\n{memory}\n"));}
    Ok(text)
}

fn status_line(text:&str)->Option<&'static str>{
    let line=text.lines().rev().find_map(|l|l.trim().trim_start_matches(['*','-',' ']).strip_prefix("STATUS:"))?;
    let label=line.trim().trim_matches(['*','`',' ','.']).to_uppercase();
    STATES.iter().copied().find(|s|*s==label)
}

// Lines like "CRITERION 2: PASS — src/a.js:12 returns 2"; the first word decides.
fn criteria_lines(text:&str,criteria:&mut [Criterion],pass:&str){
    for line in text.lines() {
        let Some(rest)=line.trim().trim_start_matches(['*','-',' ']).strip_prefix("CRITERION ") else{continue};
        let Some((n,result))=rest.split_once(':') else{continue};
        let Some(c)=n.trim().parse::<usize>().ok().and_then(|n|criteria.get_mut(n.wrapping_sub(1))) else{continue};
        let result=result.trim().trim_start_matches(['*',' ']);
        let word=result.split_whitespace().next().unwrap_or("").trim_matches(['*','`',',','.']).to_uppercase();
        c.done=word==pass && result.len()>word.len()+2;
        c.evidence=result.chars().take(400).collect();
    }
}

fn profile_id(cfg:&Config,project:&Project,name:&str)->Result<u64>{
    cfg.profiles.iter().find(|p|p.in_project(project) && same(&p.name,name)).map(|p|p.id).ok_or_else(||"Bu projede böyle bir profil yok.".into())
}

pub fn run(db:&mut Connection,project:&Project,id:u64,profile:&str)->Result<Value>{
    let cfg=Config::read(db)?;
    let t=get(db,project.id,id)?;
    if t.state==DONE {return Err("Görev kapalı. Yeniden açmak için task set kullanın.".into())}
    let p=profile_id(&cfg,project,profile)?;
    let prompt=context(db,project.id,&t)?+"Work only on this task and its files. At the very end write exactly:
STATUS: <COMPLETED BUT UNVERIFIED | PARTIALLY COMPLETED | INCONCLUSIVE | BLOCKED | FAILED>
CRITERION <n>: DONE|OPEN — <evidence>
LEFT OFF: <up to 10 lines: what is done, what remains, the next step>";
    let req=Request{project:project.id,profile:p,edit:true,files:t.files.clone(),model:t.model.clone(),effort:t.effort.clone(),
        prompt,task:id,..Default::default()};
    db.execute("UPDATE tasks SET owner=?1,updated=?2 WHERE id=?3",params![p,now(),id]).map_err(err)?;
    let result=jobs::run_cli(db,req);
    let mut criteria=t.criteria.clone();
    let (state,progress)=match &result {
        Err(e)=>("FAILED",format!("FAILED: {}",e.lines().next().unwrap_or(""))),
        Ok(v)=>{
            let text=v["reply"]["text"].as_str().unwrap_or("");
            let changed=v["changed"].as_array().map(|a|a.iter().filter_map(|f|f.as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default();
            match status_line(text) {
                // The implementer never verifies its own work.
                Some(s)=>{
                    criteria_lines(text,&mut criteria,"DONE");
                    let s=if s==DONE {"COMPLETED BUT UNVERIFIED"}else{s};
                    let left=text.split_once("LEFT OFF:").map(|x|x.1).unwrap_or("");
                    (s,format!("{s}\nChanged: {changed}\n{}",left.trim()))
                }
                None if !changed.is_empty()=>("COMPLETED BUT UNVERIFIED",format!("COMPLETED BUT UNVERIFIED\nChanged: {changed}")),
                None=>("INCONCLUSIVE","INCONCLUSIVE: the worker reported no status and changed no file.".into()),
            }
        }
    };
    db.execute("UPDATE tasks SET state=?1,progress=?2,criteria=?3,updated=?4 WHERE id=?5",
        params![state,left_off(&progress),json!(criteria).to_string(),now(),id]).map_err(err)?;
    let mut v=result?;
    v["task"]=json!(get(db,project.id,id)?);
    Ok(v)
}

pub fn verify(db:&mut Connection,project:&Project,id:u64,profile:&str)->Result<Value>{
    let cfg=Config::read(db)?;
    let t=get(db,project.id,id)?;
    let p=profile_id(&cfg,project,profile)?;
    if t.owner==0 && t.state=="NOT STARTED" {return Err("Görev henüz yürütülmedi.".into())}
    if p==t.owner {return Err("Denetimi görevi yapan profilden farklı bir profil yapmalı.".into())}
    if api_only(&cfg.profile(p)?.provider) {return Err("Denetim için dosya okuyabilen bir profil seçin.".into())}
    let commands=if project.test.is_empty(){"`git status` and `git diff`".to_string()}else{format!("`{}`, `git status` and `git diff`",project.test)};
    let prompt=context(db,project.id,&t)?+&format!("Files: {:?}
You are the independent checker. Do not trust the implementer's report: open the files and check each criterion yourself.
Claude and Gemini checkers may run only {commands}, each as one plain command. If something is refused or unavailable, judge from the files and say so.
At the very end write exactly one line per criterion and then the status:
CRITERION <n>: PASS|FAIL — <evidence: file:line or what you observed>
STATUS: COMPLETED AND VERIFIED only if every criterion passes with evidence; otherwise COMPLETED BUT UNVERIFIED, PARTIALLY COMPLETED, INCONCLUSIVE, BLOCKED or FAILED",t.files);
    // A check reads and compares; a lighter model and low effort keep it cheap.
    let model=if cfg.profile(p)?.provider=="Claude" {"sonnet".to_string()} else {String::new()};
    let v=jobs::run_waiting(db,Request{project:project.id,profile:p,prompt,task:id,check:true,model,effort:"low".into(),..Default::default()},true)?;
    let text=v["reply"]["text"].as_str().unwrap_or("");
    let mut criteria=t.criteria.clone();
    for c in &mut criteria {c.done=false;c.evidence.clear();}
    criteria_lines(text,&mut criteria,"PASS");
    let all=criteria.iter().all(|c|c.done);
    let state=match status_line(text) {Some(DONE) if all=>DONE, Some(DONE)|None=>"COMPLETED BUT UNVERIFIED", Some(s)=>s};
    let failed:Vec<String>=criteria.iter().enumerate().filter(|(_,c)|!c.done).map(|(i,c)|format!("{}. {}",i+1,c.text)).collect();
    let progress=if state==DONE {format!("{DONE} by profile {p}")}
        else {format!("{state}: check by profile {p}\nOpen criteria:\n{}\n{}",failed.join("\n"),t.progress)};
    db.execute("UPDATE tasks SET state=?1,progress=?2,criteria=?3,verifier=?4,owner=CASE WHEN ?1=?6 THEN 0 ELSE owner END,updated=?5 WHERE id=?7",
        params![state,left_off(&progress),json!(criteria).to_string(),p,now(),DONE,id]).map_err(err)?;
    let mut v=v;
    v["task"]=json!(get(db,project.id,id)?);
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tasks_live_in_the_database_with_owners_and_checks(){
        let db=database(std::path::Path::new(":memory:")).unwrap();
        let dir=std::env::current_dir().unwrap();
        let project=Project{id:7,path:dir.display().to_string(),..Default::default()};
        let new=|files:Vec<&str>|New{title:"Fix".into(),prompt:"Fix it".into(),criteria:vec!["Tests pass".into(),"No new deps".into()],
            files:files.into_iter().map(String::from).collect(),model:String::new(),effort:"low".into()};
        assert!(create(&db,&project,new(vec![])).is_err(), "A task names its files");
        assert!(create(&db,&project,new(vec!["package.json"])).is_err(), "Manifests stay out of tasks");
        let id=create(&db,&project,new(vec!["src/main.rs"])).unwrap();
        assert_eq!(get(&db,7,id).unwrap().state,"NOT STARTED");
        assert!(get(&db,8,id).is_err(), "Tasks are per project");

        db.execute("UPDATE tasks SET owner=3 WHERE id=?1",[id]).unwrap();
        assert!(check_owner(&db,7,&["src/main.rs".into()],4,0).unwrap_err().contains(&format!("#{id}")));
        assert!(check_owner(&db,7,&[],4,0).is_err(), "Project-wide writes wait for owned tasks");
        check_owner(&db,7,&["src/other.rs".into()],4,0).unwrap();
        check_owner(&db,7,&["src/main.rs".into()],3,0).unwrap();
        check_owner(&db,7,&["src/main.rs".into()],4,id).unwrap();

        assert!(set(&db,7,id,DONE,None).is_err(), "Only verification closes a task");
        let t=set(&db,7,id,"BLOCKED",Some(&"line\n".repeat(40))).unwrap();
        assert_eq!((t.state.as_str(),t.progress.lines().count()),("BLOCKED",15));
        set_note(&db,7,"Goal: ship").unwrap();
        assert!(set_note(&db,7,&"x\n".repeat(151)).is_err());
        assert_eq!(list(&db,7).unwrap()["note"],"Goal: ship");
        assert_eq!(release(&db,7,id).unwrap().owner,0);

        let reply="Checked.\n**CRITERION 1:** PASS — src/main.rs:3 ok\nCRITERION 2: FAIL — adds a crate\nCRITERION 9: PASS — x\nSTATUS: completed and verified";
        let mut c=get(&db,7,id).unwrap().criteria;
        criteria_lines(reply,&mut c,"PASS");
        assert!(c[0].done && !c[1].done && c[1].evidence.contains("crate"));
        assert_eq!(status_line(reply),Some(DONE));
        assert_eq!(status_line("STATUS: maybe"),None);
        let mut c=vec![Criterion{text:"a".into(),..Default::default()}];
        criteria_lines("CRITERION 1: PASS",&mut c,"PASS");
        assert!(!c[0].done, "A pass needs evidence");
    }
}

pub const GUIDE:&str="Accora yönetici kuralları
- Karar ver, kod yazma: işi küçük, bağımsız ve doğrulanabilir görevlere böl (task new). Her görevde net kabul kriterleri ve yazacağı dosyalar olsun.
- Önce accora usage ile kotaya bak. Okuma, tarama ve rutin işler için en ucuz uygun profili, zor işler için güçlü modeli seç.
- Görevi bir profile ver (task run). Görevin dosyaları, görev kapanana kadar o profilindir; başka profil yazamaz.
- Biten görevi farklı bir profile denetlet (task verify). Yalnız her kriter kanıtla geçerse görev COMPLETED AND VERIFIED olur ve kapanır.
- Çalışanın raporuna güvenme. Kriteri gevşetme, testleri geçsin diye değiştirme. Eksikse görevi açık bırak veya düzeltme görevi aç.
- Proje hafızasını (task note) kısa tut: hedef, kararlar, sıradaki adım. Ayrıntı görevde, geçmiş git'te durur.
- Durumlar: COMPLETED AND VERIFIED · COMPLETED BUT UNVERIFIED · PARTIALLY COMPLETED · INCONCLUSIVE · BLOCKED · FAILED · NOT STARTED.";

pub fn cli(db:&mut Connection,project:&Project,args:&[String])->Result<Value>{
    let text=|parts:&[String]|->Result<String>{
        let joined=parts.join(" ");
        if joined!="-" {return Ok(joined)}
        let mut input=String::new();
        std::io::Read::read_to_string(&mut std::io::Read::take(std::io::stdin(),16385),&mut input).map_err(err)?;
        Ok(input)
    };
    let id=|s:&String|s.trim_start_matches('#').parse::<u64>().map_err(|_|"Geçersiz görev numarası.".to_string());
    match args {
        [] => Err(crate::commands::HELP.into()),
        [c] if c=="list" => list(db,project.id),
        [c] if c=="guide" => Ok(json!(GUIDE)),
        [c] if c=="note" => Ok(json!({"note":note(db,project.id)?})),
        [c,rest @ ..] if c=="note" => {set_note(db,project.id,&text(rest)?)?;Ok(json!({"note":note(db,project.id)?}))}
        [c,n] if c=="show" => Ok(json!(get(db,project.id,id(n)?)?)),
        [c,n] if c=="release" => Ok(json!(release(db,project.id,id(n)?)?)),
        [c,n,p] if c=="run" => run(db,project,id(n)?,p),
        [c,n,p] if c=="verify" => verify(db,project,id(n)?,p),
        [c,n,state,rest @ ..] if c=="set" => {
            let progress=if rest.is_empty(){None}else{Some(text(rest)?)};
            Ok(json!(set(db,project.id,id(n)?,state,progress.as_deref())?))
        }
        [c,rest @ ..] if c=="new" => {
            let mut t=New{title:String::new(),prompt:String::new(),criteria:vec![],files:vec![],model:String::new(),effort:String::new()};
            let mut tail=rest;
            while let [flag,value,more @ ..]=tail {
                match flag.as_str() {
                    "--criterion"=>t.criteria.push(value.clone()),
                    "--file"=>t.files.push(value.replace('\\',"/")),
                    "--model"=>t.model=value.clone(),
                    "--effort"=>t.effort=value.clone(),
                    _=>break,
                }
                tail=more;
            }
            let [title,prompt @ ..]=tail else{return Err(crate::commands::HELP.into())};
            if prompt.is_empty() {return Err(crate::commands::HELP.into())}
            t.title=title.clone();
            t.prompt=text(prompt)?;
            Ok(json!({"id":create(db,project,t)?}))
        }
        _ => Err(crate::commands::HELP.into()),
    }
}

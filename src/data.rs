use rusqlite::{Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::{env, fs, path::{Path, PathBuf}, time::{Duration, SystemTime, UNIX_EPOCH}};

pub type Result<T> = std::result::Result<T, String>;
pub fn err(e: impl std::fmt::Display) -> String { e.to_string() }

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

pub fn root() -> Result<PathBuf> {
    let dir = env::var_os("LOCALAPPDATA").ok_or("Yerel veri klasörü bulunamadı.")?;
    Ok(PathBuf::from(dir).join("Accora"))
}

pub fn open() -> Result<Connection> {
    let dir = root()?;
    fs::create_dir_all(&dir).map_err(err)?;
    database(&dir.join("accora.sqlite"))
}

pub(crate) fn database(path: &Path) -> Result<Connection> {
    let db = Connection::open(path).map_err(err)?;
    db.busy_timeout(Duration::from_secs(4)).map_err(err)?;
    db.execute_batch("
        CREATE TABLE IF NOT EXISTS config (id INTEGER PRIMARY KEY, json TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS runs (
            id INTEGER PRIMARY KEY AUTOINCREMENT, project INTEGER, profile INTEGER,
            state TEXT, started INTEGER, heartbeat INTEGER);
        CREATE TABLE IF NOT EXISTS usage (
            profile INTEGER, day TEXT, input INTEGER, output INTEGER,
            cache_read INTEGER, cache_write INTEGER, PRIMARY KEY(profile, day));
        CREATE TABLE IF NOT EXISTS team_reports (
            id INTEGER PRIMARY KEY AUTOINCREMENT, project INTEGER UNIQUE, state TEXT,
            heartbeat INTEGER, report TEXT);
        CREATE TABLE IF NOT EXISTS tasks (
            id INTEGER PRIMARY KEY AUTOINCREMENT, project INTEGER NOT NULL, title TEXT NOT NULL,
            prompt TEXT NOT NULL, criteria TEXT NOT NULL, files TEXT NOT NULL, owner INTEGER NOT NULL,
            verifier INTEGER NOT NULL, model TEXT NOT NULL, effort TEXT NOT NULL, state TEXT NOT NULL,
            progress TEXT NOT NULL, created INTEGER NOT NULL, updated INTEGER NOT NULL);
        CREATE TABLE IF NOT EXISTS plans (project INTEGER PRIMARY KEY, goal TEXT NOT NULL, saved INTEGER NOT NULL,
            plan TEXT NOT NULL, done TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS notes (project INTEGER PRIMARY KEY, text TEXT NOT NULL, updated INTEGER NOT NULL);
    ").map_err(err)?;
    Ok(db)
}

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Limit {
    pub used: f64,
    pub reset: u64,
}

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Quota {
    pub short: Option<Limit>,
    pub weekly: Option<Limit>,
    pub observed: u64,
    pub checked: u64,
    pub error: Option<String>,
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Access {
    pub read: bool,
    pub edit: bool,
    pub create: bool,
    pub terminal: bool,
}

impl Default for Access {
    fn default() -> Self {
        Self { read:true, edit:false, create:false, terminal:false }
    }
}

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Profile {
    pub id: u64,
    pub name: String,
    pub provider: String,
    pub project: u64,
    pub favorite: bool,
    pub automatic: bool,
    pub fast: bool,
    pub access: Access,
    pub quota: Quota,
}

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Role {
    pub name: String,
    pub provider: String,
    pub profile: u64,
    pub model: String,
}

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Project {
    pub id: u64,
    pub name: String,
    pub path: String,
    pub external: bool,
    pub allow_edits: bool,
    // The one command Claude workers may run. The user sets it; with wide authority a team may fill an empty one.
    #[serde(skip_serializing_if="String::is_empty")]
    pub test: String,
    // Set only by the user: workers may run any command, installs included. Risky commands stay denied.
    #[serde(skip_serializing_if="std::ops::Not::not")]
    pub wide: bool,
    pub roles: Vec<Role>,
    pub repositories: Vec<String>,
    // An explicit allowlist. Older projects continue to use profile defaults.
    #[serde(skip_serializing_if="Option::is_none")]
    pub grants: Option<std::collections::BTreeMap<u64,Grant>>,
}

#[derive(Clone,Copy,Default,Serialize,Deserialize,Debug,PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Grant {
    pub edit:bool,
    pub create:bool,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Config {
    pub revision: u64,
    pub next: u64,
    pub profiles: Vec<Profile>,
    pub projects: Vec<Project>,
    pub parallel: usize,
    pub external: bool,
    pub reserve: u8,
    pub history: usize,
    pub language: String,
    pub still: bool,
    // Set only by the user: new projects get wide authority, writes and local commands, new profiles may create files.
    #[serde(skip_serializing_if="std::ops::Not::not")]
    pub open_new: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self { revision: 0, next: 1, profiles: vec![], projects: vec![],
               parallel: 2, external: false, reserve: 10, history: 50, language:"tr".into(), still:false, open_new:false }
    }
}

pub fn same(a: &str, b: &str) -> bool {
    a.trim().to_lowercase().replace("i\u{307}", "i") == b.trim().to_lowercase().replace("i\u{307}", "i")
}

fn label(name: &str) -> bool {
    !name.trim().is_empty() && name.len() <= 96 && !name.chars().any(char::is_control)
}

// One plain command line, matched exactly by the provider's permission rule.
pub fn test_command(cmd: &str) -> bool {
    cmd.is_empty() || (cmd.len()<=160 && cmd.trim()==cmd
        && cmd.chars().all(|c| c.is_alphanumeric() || " ._-/\\:=@+,".contains(c))
        && !cmd.split(' ').any(|w| matches!(w.to_lowercase().as_str(),
            "install"|"i"|"add"|"ci"|"uninstall"|"remove"|"update"|"upgrade"|"publish"|"exec"|"dlx"|"npx")))
}

// A test command chosen by the planner. Accora runs it outside the provider's sandbox, so only common
// test tools or a file inside the project may start, and nothing may point out of the project.
pub fn planned_test(cmd: &str) -> bool {
    let lower=cmd.to_lowercase().replace('/',"\\");
    let mut words=lower.split(' ');
    let first=words.next().unwrap_or_default();
    !cmd.is_empty() && test_command(cmd) && !lower.contains("..") && !lower.contains(':') && !lower.contains("\\\\")
        && (matches!(first.trim_end_matches(".exe"),"py"|"python"|"pytest"|"node"|"npm"|"pnpm"|"yarn"|"bun"|"deno"|"cargo"|"go"|"dotnet"|"php"|"ruby"|"mvn"|"gradle"|"flutter"|"dart")
            || (first.contains('\\') && !first.starts_with('\\')))
        && !words.any(|w|w.starts_with('\\') || ["deploy","push","clean","delete","reset","wrangler","vercel","eval"].iter().any(|r|w.contains(r))
            || matches!(w,"rm"|"del"|"rd"|"rmdir"|"erase"|"-c"|"-e"|"-p"|"commit"|"login"))
}

pub fn folder(path: &Path) -> Result<PathBuf> {
    if !path.is_absolute() || !path.is_dir() {
        return Err("Var olan bir proje klasörü seçin.".into());
    }
    path.canonicalize().map_err(err)
}

impl Config {
    pub fn read(db: &Connection) -> Result<Self> {
        use rusqlite::OptionalExtension;
        let data: Option<String> = db.query_row("SELECT json FROM config WHERE id=1", [],
            |r| r.get(0)).optional().map_err(err)?;
        match data {
            Some(json) => serde_json::from_str(&json).map_err(err),
            None => Ok(Self::default()),
        }
    }

    pub fn write(&mut self, db: &Connection) -> Result<()> {
        self.revision += 1;
        db.execute("INSERT OR REPLACE INTO config VALUES (1, ?1)",
            [serde_json::to_string(&self).map_err(err)?]).map_err(err)?;
        Ok(())
    }

    // Quota readings are not settings: save() keeps the stored quotas, so they keep the revision
    // and an open settings page can still be saved while workers refresh their limits.
    pub fn write_quotas(&self, db: &Connection) -> Result<()> {
        db.execute("INSERT OR REPLACE INTO config VALUES (1, ?1)",
            [serde_json::to_string(&self).map_err(err)?]).map_err(err)?;
        Ok(())
    }

    pub fn project(&self, id: u64) -> Result<&Project> {
        self.projects.iter().find(|p| p.id == id).ok_or_else(|| "Proje bulunamadı.".into())
    }

    pub fn profile(&self, id: u64) -> Result<&Profile> {
        self.profiles.iter().find(|p| p.id == id).ok_or_else(|| "Profil bulunamadı.".into())
    }

    pub fn from_dir(&self, dir: &Path) -> Result<&Project> {
        let dir = folder(dir)?;
        self.projects.iter()
            .filter_map(|p| folder(Path::new(&p.path)).ok().map(|path| (p,path)))
            .filter(|(_,path)| dir.starts_with(path))
            .max_by_key(|(_,path)| path.components().count()).map(|(p,_)| p)
            .filter(|p| p.external && self.external)
            .ok_or_else(|| "Bu klasör için harici yönetici izni yok.".to_string())
    }

    fn validate(&self) -> Result<()> {
        if !(1..=8).contains(&self.parallel) || self.reserve>80 || self.history>500 {
            return Err("Geçersiz kaynak ayarı.".into());
        }
        for (i,p) in self.profiles.iter().enumerate() {
            let a=p.access;
            // API providers have no local tool, so they never get a terminal.
            if (!a.read && (a.edit || a.create || a.terminal)) || (api_only(&p.provider) && a.terminal) {
                return Err("Dosya erişim izinlerini kontrol edin.".into())
            }
            if !label(&p.name) || !matches!(p.provider.as_str(),"Codex"|"Claude"|"Gemini"|"DeepSeek"|"LMStudio") {
                return Err("Profil adı veya sağlayıcı geçersiz.".into());
            }
            if self.profiles[..i].iter().any(|a| same(&a.name,&p.name) || a.id==p.id) {
                return Err("Her profil için benzersiz bir ad seçin.".into());
            }
            if p.provider=="Gemini" && self.profiles[..i].iter().any(|a| a.provider=="Gemini") {
                return Err("Antigravity için yalnızca bir yerel hesap destekleniyor.".into());
            }
            if p.project!=0 { self.project(p.project)?; }
        }
        for (i,p) in self.projects.iter().enumerate() {
            if !label(&p.name) || self.projects[..i].iter().any(|q| same(&q.name,&p.name) || same(&q.path,&p.path) || q.id==p.id) {
                return Err("Proje adını ve klasörünü kontrol edin.".into());
            }
            if !test_command(&p.test) {
                return Err("Test komutu tek, basit bir komut olmalı.".into());
            }
            for (j,r) in p.roles.iter().enumerate() {
                if !label(&r.name) || p.roles[..j].iter().any(|a|same(&a.name,&r.name)) {
                    return Err("Benzersiz bir rol adı girin.".into());
                }
                if !matches!(r.provider.as_str(),"Codex"|"Claude"|"Gemini"|"DeepSeek"|"Desktop") {
                    return Err("Geçersiz rol sağlayıcısı.".into());
                }
                if r.profile!=0 {
                    let a=self.profile(r.profile)?;
                    if a.provider!=r.provider || !a.in_project(p) {
                        return Err("Rol için aynı sağlayıcıdan izinli bir profil seçin.".into());
                    }
                }
            }
        }
        Ok(())
    }

    pub fn save(mut self, db: &mut Connection) -> Result<Self> {
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
        let old=Self::read(&tx)?;
        if old.revision!=self.revision {return Err("Ayarlar değişti. Yenileyip tekrar deneyin.".into())}
        self.next=old.next;
        for project in &mut self.projects {
            if project.id==0 {
                let canonical=folder(Path::new(&project.path))?;
                if old.projects.iter().any(|p| folder(Path::new(&p.path)).ok().as_ref()==Some(&canonical)) {
                    return Err("Bu klasör zaten kayıtlı.".into());
                }
                project.id=self.next;
                self.next+=1;
                if self.open_new {project.wide=true;project.allow_edits=true;project.external=true;}
            } else if old.project(project.id)?.path!=project.path {
                return Err("Kayıtlı klasör değiştirilemez.".into());
            }
        }
        for profile in &mut self.profiles {
            if profile.id==0 {
                profile.id=self.next;
                self.next+=1;
                profile.quota=Quota::default();
                if self.open_new && profile.access.edit {profile.access.create=true;}
            } else {
                let original=old.profile(profile.id)?;
                if original.provider!=profile.provider {return Err("Sağlayıcı değiştirilemez.".into());}
                profile.quota=original.quota.clone();
            }
        }
        for project in &mut self.projects {
            if let Some(grants)=&mut project.grants {
                grants.retain(|id,_|self.profiles.iter().any(|p|p.id==*id && p.permits(project.id) && p.access.read && p.provider!="DeepSeek"));
            }
        }
        self.validate()?;
        let active=active_runs(&tx)?;
        for (project,profile) in active {
            self.project(project)?;
            if !self.profile(profile)?.in_project(self.project(project)?) {
                return Err("Önce çalışan görevi durdurun.".into());
            }
        }
        for p in &old.profiles {
            if self.profile(p.id).is_err() {
                tx.execute("DELETE FROM usage WHERE profile=?1",[p.id]).map_err(err)?;
                tx.execute("DELETE FROM runs WHERE profile=?1",[p.id]).map_err(err)?;
            }
        }
        trim(&tx,self.history)?;
        for p in &old.projects {
            if self.project(p.id).is_err() {
                tx.execute("DELETE FROM team_reports WHERE project=?1",[p.id]).map_err(err)?;
                tx.execute("DELETE FROM tasks WHERE project=?1",[p.id]).map_err(err)?;
                tx.execute("DELETE FROM notes WHERE project=?1",[p.id]).map_err(err)?;
                tx.execute("DELETE FROM plans WHERE project=?1",[p.id]).map_err(err)?;
            }
        }
        self.write(&tx)?;
        tx.commit().map_err(err)?;
        Ok(self)
    }
}

pub fn trim(db:&Connection, limit:usize)->Result<()> {
    if limit==0 {db.execute("DELETE FROM team_reports WHERE state NOT IN ('running','stopping')",[]).map_err(err)?;}
    db.execute("DELETE FROM runs WHERE id IN (SELECT id FROM runs WHERE state NOT IN ('running','stopping') ORDER BY id DESC LIMIT -1 OFFSET ?1)",[limit]).map_err(err)?;
    db.execute("DELETE FROM usage WHERE day < date('now','localtime','-6 days')",[]).map_err(err)?;
    Ok(())
}

pub fn active_runs(db:&Connection)->Result<Vec<(u64,u64)>> {
    db.execute("UPDATE runs SET state='interrupted' WHERE state IN ('running','stopping') AND heartbeat < ?1",[now().saturating_sub(45)]).map_err(err)?;
    let mut stmt=db.prepare("SELECT project,profile FROM runs WHERE state IN ('running','stopping')").map_err(err)?;
    let rows=stmt.query_map([],|r|Ok((r.get(0)?,r.get(1)?))).map_err(err)?;
    rows.collect::<rusqlite::Result<_>>().map_err(err)
}

/// Providers reached over an API: no local tool, terminal or session, only text and edits to listed files.
pub fn api_only(provider:&str)->bool {matches!(provider,"DeepSeek"|"LMStudio")}

impl Profile {
    pub fn in_project(&self,q:&Project)->bool {
        self.permits(q.id) && q.grants.as_ref().is_none_or(|g|self.access.read && self.provider!="DeepSeek" && g.contains_key(&self.id))
    }

    pub fn rights(&self,q:&Project)->Access {
        if !self.in_project(q) {return Access{read:false,..Access::default()}}
        match &q.grants {
            None=>self.access,
            Some(g)=>Access{read:true,edit:g[&self.id].edit && self.access.edit,create:g[&self.id].create,terminal:false},
        }
    }

    pub fn can_write(&self,project:&Project)->bool {
        let a=self.rights(project);
        project.allow_edits && a.read && (a.edit || a.create)
            && matches!(self.provider.as_str(),"Claude"|"Gemini"|"Codex"|"DeepSeek"|"LMStudio")
    }
    pub fn permits(&self, project:u64)->bool { self.project==0 || self.project==project }

    pub fn home(&self)->Result<PathBuf> {
        Ok(root()?.join("profiles").join(self.id.to_string()))
    }
}

// Ignore missing or expired windows. A passed reset time does not prove renewed capacity.
pub fn recommend<'a>(cfg:&'a Config, project:u64, provider:&str, busy:&[(u64,u64)], t:u64) -> Option<&'a Profile> {
    let scope=cfg.projects.iter().find(|q|q.id==project);
    cfg.profiles.iter().filter(|p|p.automatic && p.access.read && p.permits(project) && scope.is_none_or(|q|p.in_project(q)) && p.provider==provider && !busy.iter().any(|x|x.1==p.id))
        .filter_map(|p| {
            let q=&p.quota;
            let (s,w)=(q.short.as_ref()?,q.weekly.as_ref()?);
            // Some providers report unused windows without a reset timestamp.
            let idle = |v:&Limit| matches!(p.provider.as_str(),"Claude"|"Gemini") && v.used==0.0 && v.reset==0;
            if q.error.is_some() || t.abs_diff(q.observed)>900 ||
                (!idle(s) && s.reset<=t) || (!idle(w) && w.reset<=t) {return None}
            let headroom=100.0-s.used.max(w.used);
            if headroom<=cfg.reserve as f64 {return None}
            let priority=if !idle(w) && w.reset-t<=6*3600 {2} else if !idle(s) && s.reset-t<=1800 {1} else {0};
            Some(((priority,(headroom*100.0) as u64, (100.0-w.used) as u64),p))
        }).max_by_key(|v|v.0).map(|v|v.1)
}

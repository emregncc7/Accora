//! Small host checks around a task: which files changed and how much memory is free.
use std::{collections::HashMap, path::{Path,PathBuf}, time::{Duration,SystemTime}};

type Prints=HashMap<PathBuf,(u64,SystemTime)>;
const SKIP:[&str;10]=[".git","node_modules","target","dist","build",".venv","__pycache__",".pytest_cache",".mypy_cache",".ruff_cache"];

// Size and time of project files, so writes made through a provider's shell are reported too.
pub fn fingerprint(root:&Path)->Prints {
    let mut out=Prints::new();
    let mut dirs=vec![root.to_path_buf()];
    while let Some(dir)=dirs.pop() {
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            if out.len()>=20000 {return out}
            let Ok(kind)=e.file_type() else {continue};
            let name=e.file_name();
            if kind.is_dir() && !SKIP.iter().any(|s|name.eq_ignore_ascii_case(s)) {dirs.push(e.path())}
            else if kind.is_file() {
                if let Ok(m)=e.metadata() {out.insert(e.path(),(m.len(),m.modified().unwrap_or(SystemTime::UNIX_EPOCH)));}
            }
        }
    }
    out
}

pub fn changed(root:&Path,before:&Prints)->Vec<String> {
    let mut list:Vec<String>=fingerprint(root).into_iter().filter(|(p,v)|before.get(p)!=Some(v))
        .map(|(p,_)|p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\',"/")).collect();
    list.sort();
    list
}

/// Files written since a time, so a running task shows whether it is getting anywhere.
pub fn written_since(root:&Path,since:u64)->Vec<String> {
    let since=SystemTime::UNIX_EPOCH+Duration::from_secs(since);
    let mut list:Vec<String>=fingerprint(root).into_iter().filter(|(_,(_,t))|*t>=since)
        .map(|(p,_)|p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\',"/")).collect();
    list.sort();
    list
}

#[repr(C)]
struct Memory{len:u32,load:u32,total:u64,avail:u64,page_total:u64,page_avail:u64,virt_total:u64,virt_avail:u64,ext:u64}
#[link(name="kernel32")]
extern "system" {fn GlobalMemoryStatusEx(m:*mut Memory)->i32;}

pub fn free_mb()->u64 {
    let mut m=Memory{len:std::mem::size_of::<Memory>() as u32,load:0,total:0,avail:0,page_total:0,page_avail:0,virt_total:0,virt_avail:0,ext:0};
    if unsafe{GlobalMemoryStatusEx(&mut m)}==0 {return u64::MAX}
    m.avail>>20
}

// A new provider starts only with room to spare, unless nothing else is running.
pub const LOW_MEMORY_MB:u64=1500;

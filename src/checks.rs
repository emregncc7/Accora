//! Small host checks around a task: which files changed, the project's own test, free memory.
use crate::data::{err,Result};
use std::{collections::HashMap, io::Read, os::windows::process::CommandExt, path::{Path,PathBuf},
    process::{Command,Stdio}, time::{Duration,Instant,SystemTime}};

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

// A long package install writes only into folders that are left out above.
pub fn installed_since(root:&Path,since:u64)->bool {
    let since=SystemTime::UNIX_EPOCH+Duration::from_secs(since);
    [".venv",".venv/Lib/site-packages","node_modules","target"].iter()
        .any(|d|root.join(d).metadata().and_then(|m|m.modified()).is_ok_and(|t|t>=since))
}

// Did the test fail before the work? A project without any code yet is new, not broken.
pub fn broken_before(root:&Path,test:&str)->Result<bool> {
    Ok(!test.is_empty() && fingerprint(root).keys().any(|p|crate::scope::source(p)) && !run_test(root,test)?.0)
}

// The project's test command, already limited to one plain command line. Returns success and the output tail.
pub fn run_test(root:&Path,test:&str)->Result<(bool,String)> {
    // Closing the job ends the whole test tree, so leftover children cannot hold the pipes open.
    let (job,mut child)=crate::process::spawn(Command::new(crate::providers::system("cmd.exe")).args(["/D","/C",test]).current_dir(root)
        .creation_flags(crate::providers::HIDDEN).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()))
        .map_err(err)?;
    let read=|mut r:Box<dyn Read+Send>|std::thread::spawn(move||{let mut v=Vec::new();let _=r.by_ref().take(4<<20).read_to_end(&mut v);v});
    let out=read(Box::new(child.stdout.take().unwrap()));
    let errs=read(Box::new(child.stderr.take().unwrap()));
    let start=Instant::now();
    let status=loop {
        if let Some(s)=child.try_wait().map_err(err)? {break Some(s)}
        if start.elapsed()>Duration::from_secs(300) {let _=child.kill();break None}
        std::thread::sleep(Duration::from_millis(200));
    };
    drop(job);
    let mut text=String::from_utf8_lossy(&out.join().unwrap_or_default()).into_owned();
    text.push_str(&String::from_utf8_lossy(&errs.join().unwrap_or_default()));
    let tail:String=text.trim_end().chars().rev().take(3000).collect::<Vec<_>>().into_iter().rev().collect();
    Ok((status.is_some_and(|s|s.success()), if status.is_none(){format!("Test 5 dakikada bitmedi.\n{tail}")}else{tail}))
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

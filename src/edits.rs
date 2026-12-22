//! Providers only read. The host checks every operation before writing anything.
use crate::data::{err,Access,Result};
use serde::Deserialize;
use std::{fs::{File,OpenOptions}, io::{Read,Seek,Write},
    os::windows::{fs::{MetadataExt,OpenOptionsExt},io::AsRawHandle}, path::{Path,PathBuf}};

pub fn prompt(access:Access, request:&crate::jobs::Request)->String {
    prompt_with(access,request,"You have read-only tools. Inspect only relevant files.")
}

pub fn prompt_with(access:Access, request:&crate::jobs::Request, source:&str)->String {
    let scope=if request.files.is_empty(){String::new()}else{format!("Only write these paths: {:?}. ",request.files)};
    format!(r#"Accora applies your changes. {source} Never run commands. Output just a JSON array, no Markdown. Existing file edits allowed: {}. New files allowed: {}. Use {{"path":"src/a.ts","old":"exact unique snippet","new":"replacement"}} for edits. For creation omit old and send complete content in new. Paths relative to project root, existing folders, UTF-8 source/text only, no hidden files, secrets, dependencies or deletions. Max 24 operations. Return [] if unable.
{scope}Task:
{}"#,access.edit,access.create,request.prompt)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Change {
    path:String,
    old:Option<String>,
    new:String,
}

const INVALID:&str="Güvenli bir proje kaynak dosyası seçin.";
const REPARSE:u32=0x400;
const OPEN_REPARSE:u32=0x00200000;
const BACKUP_SEMANTICS:u32=0x02000000;
const MAX:usize=2*1024*1024;

fn source(path:&Path)->bool {
    matches!(path.extension().and_then(|s|s.to_str()),Some("py"|"rs"|"go"|"js"|"ts"|"jsx"|"tsx"|"java"|"cs"|"cpp"|"c"|"h"|"php"|"rb"|"vue"|"swift"|"kt"|"sql"))
}

fn skip(name:&str)->bool {
    name.starts_with('.') || matches!(name,"node_modules"|"venv"|"__pycache__"|"vendor"|"target"|"build"|"dist"|"out"|"coverage"|"artifacts"|"data"|"generated"|"cache"|"secrets"|"credentials")
}

pub(crate) enum Purpose { Read, Directory, Edit }

pub(crate) fn checked_path(root:&Path, name:&str, guards:&mut Vec<File>, purpose:Purpose)->Result<PathBuf>{
    if name.len()>512 {return Err(INVALID.into())}
    if matches!(purpose,Purpose::Directory) && (name=="." || name.is_empty()) {return Ok(root.to_owned())}
    let mut path=root.to_owned();
    let mut parts=name.split(['/','\\']).peekable();
    while let Some(part)=parts.next() {
        let lower=part.to_lowercase();
        let base=lower.split('.').next().unwrap_or("").trim_end();
        if part.is_empty() || part.ends_with([' ','.']) || part.contains([':', '*', '?', '<', '>', '"','|','~'])
            || part.contains(char::is_control) || skip(&lower)
            || matches!(base,"aux"|"nul"|"con"|"prn"|"clock$"|"conin$"|"conout$"|"credentials"|"secrets"|"agents"|"claude"|"gemini")
            || lower.starts_with("id_rsa") || lower.starts_with("id_ed25519")
            || matches!(purpose,Purpose::Edit) && matches!(lower.as_str(),"package.json"|"package-lock.json"|"composer.json"|"cargo.toml"|"pyproject.toml"|"requirements.txt"|"pnpm-lock.yaml"|"build.rs")
            || (base.starts_with("com") || base.starts_with("lpt")) && base.chars().count()==4 && base.chars().nth(3).is_some_and(char::is_numeric)
        {return Err(INVALID.into())}
        path.push(part);
        if parts.peek().is_some() || matches!(purpose,Purpose::Directory){
            // Hold parents without FILE_SHARE_DELETE so junctions cannot be swapped in.
            let dir=OpenOptions::new().read(true).share_mode(3)
                .custom_flags(OPEN_REPARSE|BACKUP_SEMANTICS).open(&path).map_err(err)?;
            let meta=dir.metadata().map_err(err)?;
            if !meta.is_dir() || meta.file_attributes() & REPARSE!=0 {return Err(INVALID.into())}
            guards.push(dir);
        }
    }
    if !path.starts_with(root) || !(matches!(purpose,Purpose::Directory) || source(&path) ||
        matches!(path.extension().and_then(|s|s.to_str()),Some("css"|"scss"|"html"|"svg"|"md"|"txt"|"svelte"|"mjs"|"cjs"|"dart"|"tsx"|"hpp"|"json"|"yaml"|"yml"|"toml"|"xml"|"rsx"|"glsl"|"shader"|"hlsl"))) {
        return Err(INVALID.into())
    }
    Ok(path)
}

// A target for a worker that writes itself in a project with wide authority: any project file, also in a
// folder that does not exist yet, but no secrets, agent instructions, Git data or links out of the project.
pub(crate) fn wide_path(root:&Path,name:&str)->Result<PathBuf>{
    let bad=||format!("{INVALID} ({name})");
    if name.is_empty() || name.len()>512 {return Err(INVALID.into())}
    let mut path=root.to_owned();
    for part in name.split(['/','\\']) {
        let lower=part.to_lowercase();
        let base=lower.split('.').next().unwrap_or("").trim_end();
        if part.is_empty() || part.ends_with([' ','.']) || part.contains([':','*','?','<','>','"','|','~','(',')','[',']','{','}'])
            || part.contains(char::is_control) || lower==".git" || lower.starts_with(".env")
            || ["id_rsa","id_ed25519","secrets","credentials"].iter().any(|s|lower.starts_with(s))
            || [".pem",".key",".pfx"].iter().any(|s|lower.ends_with(s))
            || matches!(base,"aux"|"nul"|"con"|"prn"|"clock$"|"conin$"|"conout$"|"agents"|"claude"|"gemini")
            || (base.starts_with("com") || base.starts_with("lpt")) && base.chars().count()==4 && base.chars().nth(3).is_some_and(char::is_numeric)
        {return Err(bad())}
        path.push(part);
        if path.symlink_metadata().is_ok_and(|m|m.file_attributes() & REPARSE!=0) {return Err(bad())}
    }
    Ok(path)
}

// Rust's Windows MetadataExt::number_of_links is unstable.
fn single_link(file:&File)->bool {
    #[repr(C)]
    #[derive(Default)]
    struct Info { attributes_times_volume_size:[u32;10], links:u32, index:[u32;2] }
    #[link(name="kernel32")]
    extern "system" { fn GetFileInformationByHandle(h:*mut std::ffi::c_void, data:*mut Info)->i32; }
    let mut info=Info::default();
    // SAFETY: live file handle and a writable BY_HANDLE_FILE_INFORMATION.
    unsafe { GetFileInformationByHandle(file.as_raw_handle(),&mut info)!=0 && info.links==1 }
}

pub(crate) fn open_source(path:&Path,edit:bool)->Result<File>{
    let f=OpenOptions::new().read(true).write(edit).share_mode(1)
        .custom_flags(OPEN_REPARSE).open(path).map_err(err)?;
    let meta=f.metadata().map_err(err)?;
    if !meta.is_file() || meta.file_attributes() & REPARSE!=0 || !single_link(&f)
        || meta.len()>MAX as u64 {return Err(INVALID.into())}
    Ok(f)
}

pub(crate) fn root_guard(root:&Path)->Result<File>{
    let guard=OpenOptions::new().read(true).share_mode(3)
        .custom_flags(BACKUP_SEMANTICS|OPEN_REPARSE).open(root).map_err(err)?;
    let meta=guard.metadata().map_err(err)?;
    if !meta.is_dir() || meta.file_attributes() & REPARSE!=0 {return Err(INVALID.into())}
    Ok(guard)
}

// For a provider without tools: the listed files as text, checked like any write target.
pub fn listed_sources(root:&Path, files:&[String], nested:&[PathBuf], limit:usize)->Result<String> {
    let mut text=String::new();
    for name in files {
        let path=checked_path(root,name,&mut vec![root_guard(root)?],Purpose::Edit)?;
        if in_nested_project(&path,nested) {return Err("Dosya görev kapsamının dışında.".into())}
        if !path.try_exists().map_err(err)? {
            text.push_str(&format!("\n--- {name} (missing)\n"));
            continue
        }
        let mut body=String::new();
        open_source(&path,false)?.read_to_string(&mut body).map_err(|_|INVALID)?;
        if body.contains('\0') {return Err(INVALID.into())}
        text.push_str(&format!("\n--- {name}\n{body}\n"));
        if text.len()>limit {return Err("Seçili dosyalar bu görev için çok büyük.".into())}
    }
    Ok(text)
}

pub(crate) fn in_nested_project(path:&Path,nested:&[PathBuf])->bool {
    nested.iter().any(|d|path.ancestors().any(|a|a.to_string_lossy().to_lowercase()==d.to_string_lossy().to_lowercase()))
}

struct Pending {
    path:PathBuf,
    file:Option<File>,
    before:String,
    after:String,
    created:bool,
}

fn write(file:&mut File,text:&str)->std::io::Result<()>{
    file.rewind()?;
    file.write_all(text.as_bytes())?;
    file.set_len(text.len() as u64)
}

pub fn validate_files(root:&Path,files:&[String],wide:bool)->Result<()> {
    for file in files {
        if wide {wide_path(root,file)?;continue}
        if file.len()>512 {return Err(INVALID.into())}
        checked_path(root,file,&mut Vec::new(),Purpose::Edit)?;
    }
    Ok(())
}

pub fn apply_scoped(root:&Path,access:Access,answer:&str,allowed:&[String],nested:&[PathBuf])->Result<Vec<String>> {
    if !access.read || answer.len()>MAX {return Err(INVALID.into())}
    let body=answer.trim();
    let body=body.strip_prefix("```json").or_else(||body.strip_prefix("```")).and_then(|s|s.strip_suffix("```")).unwrap_or(body);
    let ops:Vec<Change>=serde_json::from_str(body.trim()).map_err(|_|"Model geçerli bir değişiklik listesi döndürmedi.")?;
    if ops.is_empty() || ops.len()>24 {return Err("Model 1–24 değişiklik döndürmeli.".into())}
    let mut guards=vec![root_guard(root)?];
    let mut files:Vec<Pending>=Vec::new();
    let mut names=Vec::new();
    for op in ops {
        let create=op.old.is_none();
        if (create && !access.create) || (!create && !access.edit) {return Err("Profil bu dosya işlemine kapalı.".into())}
        if op.new.contains('\0') || op.path.len()>512 {return Err(INVALID.into())}
        let path=checked_path(root,&op.path,&mut guards,Purpose::Edit)?;
        let key=op.path.replace('\\',"/");
        if (!allowed.is_empty() && !allowed.contains(&key)) ||
            in_nested_project(&path,nested){
            return Err("Dosya görev kapsamının dışında.".into())
        }
        let index=names.iter().position(|n:&String|n.to_lowercase()==key.to_lowercase());
        let change=if let Some(i)=index {
            if create || files[i].created || names[i]!=key {return Err(INVALID.into())}
            &mut files[i]
        } else {
            let mut before=String::new();
            let file=if create {
                if path.try_exists().map_err(err)? {return Err("Hedef dosya zaten var.".into())}
                None
            } else {
                let mut f=open_source(&path,true)?;
                f.read_to_string(&mut before).map_err(err)?;
                if before.contains('\0') {return Err(INVALID.into())}
                Some(f)
            };
            names.push(key);
            files.push(Pending{path,file,after:before.clone(),before,created:create});
            files.last_mut().unwrap()
        };
        if let Some(old)=op.old {
            let normalize=|s:String| if change.before.contains("\r\n"){s.replace("\r\n","\n").replace('\n',"\r\n")}else{s};
            let old=normalize(old);
            let new=normalize(op.new);
            if old.trim().is_empty() || !change.after.contains(&old) || change.after.find(&old)!=change.after.rfind(&old) {
                return Err("Eski metin dosyada tek bir yerde eşleşmedi. Değişiklik uygulanmadı.".into())
            }
            change.after=change.after.replacen(&old,&new,1);
        }else{change.after=op.new}
        if change.after.trim().is_empty() || change.after.len()>MAX {return Err(INVALID.into())}
    }
    if files.iter().any(|f|f.before==f.after) {return Err("Değişiklik bulunamadı.".into())}
    for i in 0..files.len(){
        let f=&mut files[i];
        let result=if f.created {
            OpenOptions::new().write(true).create_new(true).share_mode(1).open(&f.path).map(|file|f.file=Some(file))
        }else{Ok(())}.and_then(|()|write(f.file.as_mut().unwrap(),&f.after));
        if let Err(e)=result {
            let mut restored=true;
            for f in files[..=i].iter_mut().rev(){
                if let Some(mut file)=f.file.take(){
                    if f.created {drop(file);restored &= std::fs::remove_file(&f.path).is_ok()}
                    else {restored &= write(&mut file,&f.before).is_ok()}
                }
            }
            return Err(if restored {err(e)}else{"Yazma geri alınamadı. Dosyaları kontrol edin.".into()})
        }
    }
    Ok(names)
}

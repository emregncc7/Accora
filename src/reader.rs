//! A per-task, read-only MCP process on inherited stdio. No listener or persistent index.
use crate::{data::{self,err,folder,Config,Profile,Project,Result},edits::{self,Purpose}};
use rusqlite::{Connection,OpenFlags};
use serde_json::{json,Value};
use std::{fs::File,io::{self,BufRead,Read,Write},path::{Path,PathBuf},process::Command};

pub fn configure(cmd:&mut Command,p:&Profile,project:&Project,mode:&str)->Result<()> {
    if !p.access.read || !p.in_project(project) {return Err("Proje okuma izni kapalı.".into())}
    let exe=std::env::current_exe().map_err(err)?;
    let exe=exe.to_str().ok_or("Geçersiz uygulama yolu.")?;
    // The only allowed server is this executable, with no project-controlled command or arguments.
    let config=format!(r#"mcp_servers={{accora={{command={},args=["--project-reader","{}","{}","{}"],env_vars=["LOCALAPPDATA"],required=true,enabled_tools=["read_file","list_files","find_text"]}}}}"#,
        json!(exe),p.id,project.id,mode);
    cmd.args(["-c",&config]);
    Ok(())
}

pub(crate) struct Reader {
    root:PathBuf,
    nested:Vec<PathBuf>,
}

impl Reader {
    pub(crate) fn authorized(cfg:&Config,profile:u64,project:u64,mode:&str)->Result<Self>{
        let p=cfg.profile(profile)?;
        let q=cfg.project(project)?;
        let permitted=match mode {
            "local"=>cfg.external && q.external,
            "terminal"=>p.rights(q).terminal,
            "desktop"=>true,
            _=>false,
        };
        if !permitted || !p.in_project(q) || !p.access.read || p.provider!="Codex" {
            return Err("Project access denied".into())
        }
        let root=folder(Path::new(&q.path))?;
        let nested=cfg.projects.iter().filter(|s|s.id!=q.id).filter_map(|s|folder(s.path.as_ref()).ok())
            .filter(|d|d.starts_with(&root)).collect();
        Ok(Self{root,nested})
    }

    fn path(&self,name:&str,kind:Purpose,locks:&mut Vec<File>)->Result<PathBuf>{
        let path=edits::checked_path(&self.root,name,locks,kind)?;
        if edits::in_nested_project(&path,&self.nested) {return Err("Nested project".into())}
        Ok(path)
    }

    pub(crate) fn call(&self,name:&str,args:&Value)->Result<String>{
        if name=="read_file" && args.get("also").is_some(){
            let extra=args["also"].as_array().filter(|v|v.len()<=3).ok_or("Up to three related paths")?;
            let mut paths=vec![args["path"].as_str().ok_or("Missing path")?];
            for v in extra {
                let item=v.as_str().ok_or("Invalid path")?;
                if !paths.contains(&item) {paths.push(item)}
            }
            let mut bundle=serde_json::Map::new();
            let mut size=0;
            for file in paths {
                let piece=self.call("read_file",&json!({"path":file,"start":args["start"],"lines":args["lines"]}))?;
                size+=piece.len()+file.len();
                if size>16384{return Err("Narrow the line range".into())}
                bundle.insert(file.into(),Value::String(piece));
            }
            return Ok(Value::Object(bundle).to_string())
        }
        let mut locks=vec![edits::root_guard(&self.root)?];
        let path=args["path"].as_str().unwrap_or(".");
        if name=="read_file" {
            let file=self.path(path,Purpose::Read,&mut locks)?;
            let mut text=String::new();
            edits::open_source(&file,false)?.read_to_string(&mut text).map_err(err)?;
            if text.contains('\0'){return Err("Binary file".into())}
            let start=args["start"].as_u64().unwrap_or(1).clamp(1,2_097_152) as usize;
            let count=args["lines"].as_u64().unwrap_or(120).clamp(1,300) as usize;
            let mut output=String::new();
            for line in text.split_inclusive('\n').skip(start-1).take(count) {
                if output.len()+line.len()>16384 {break}
                output.push_str(line);
            }
            if output.is_empty() && !text.is_empty(){return Err("No readable lines".into())}
            return Ok(output)
        }
        let search=match name {
            "list_files"=>None,
            "find_text"=>Some(args["query"].as_str().filter(|s|!s.is_empty()&&s.len()<=240).ok_or("Query required")?),
            _=>return Err("Unknown tool".into())
        };
        let mut dirs=vec![path.to_string()];
        let mut out=String::new();
        let mut entries=0;
        let mut bytes=0;
        let mut hits=0;
        while let Some(dir)=dirs.pop(){
            let mut pins=Vec::new();
            let base=self.path(&dir,Purpose::Directory,&mut pins)?;
            for entry in base.read_dir().map_err(err)?.flatten(){
                entries+=1;
                if entries>1200 || bytes>=4*1024*1024 || hits>=60 || out.len()>8000 {
                    out.push_str("[limited; narrow the directory]");
                    return Ok(out)
                }
                let Ok(rel)=entry.path().strip_prefix(&self.root).map(|p|p.to_string_lossy().replace('\\',"/")) else {continue};
                let Ok(kind)=entry.file_type() else {continue};
                let mut guard=Vec::new();
                if kind.is_dir(){
                    if self.path(&rel,Purpose::Directory,&mut guard).is_err(){continue}
                    if search.is_some(){dirs.push(rel)}else{out.push_str(&format!("{rel}/\n"));hits+=1}
                }else if kind.is_file(){
                    let Ok(full)=self.path(&rel,Purpose::Read,&mut guard) else {continue};
                    if let Some(query)=search {
                        let Ok(mut f)=edits::open_source(&full,false) else {continue};
                        let mut text=String::new();
                        bytes+=f.metadata().map_err(err)?.len();
                        if f.read_to_string(&mut text).is_err() || text.contains('\0'){continue}
                        for (i,line) in text.lines().enumerate().filter(|(_,l)|l.contains(query)).take(5){
                            out.push_str(&format!("{rel}:{}: {}\n",i+1,&line[..line.floor_char_boundary(240)]));
                            hits+=1;
                        }
                    }else{out.push_str(&format!("{rel}\n"));hits+=1}
                }
            }
        }
        Ok(out)
    }
}

fn tools()->Value{
    let tool=|name:&str,description:&str,properties:Value,required:Vec<&str>|json!({
        "name":name,"description":description,"annotations":{"readOnlyHint":true,"openWorldHint":false},
        "inputSchema":{"type":"object","properties":properties,"required":required,"additionalProperties":false}
    });
    let path=json!({"type":"string","description":"Project-relative path"});
    json!({"tools":[
        tool("read_file","Read project text. Batch up to 3 other known paths via also. First line is 1.",
            json!({"path":path,"also":{"type":"array","items":{"type":"string"},"maxItems":3},
                "start":{"type":"integer"},"lines":{"type":"integer"}}),vec!["path"]),
        tool("list_files","List a project directory. Defaults to the root.",json!({"path":path}),vec![]),
        tool("find_text","Bounded recursive literal search in a project directory.",
            json!({"path":path,"query":{"type":"string"}}),vec!["query"])
    ]})
}

pub fn serve(args:&[String])->Result<()>{
    let [profile,project,mode]=args else{return Err("Invalid arguments".into())};
    let (profile,project)=(profile.parse().map_err(err)?,project.parse().map_err(err)?);
    let db=Connection::open_with_flags(data::root()?.join("accora.sqlite"),OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(err)?;
    db.busy_timeout(std::time::Duration::from_secs(4)).map_err(err)?;
    let reader=||Reader::authorized(&Config::read(&db)?,profile,project,mode);
    let initial=reader()?;
    let mut input=io::stdin().lock();
    let mut output=io::stdout().lock();
    loop {
        let mut line=String::new();
        let n=(&mut input).take(65537).read_line(&mut line).map_err(err)?;
        if n==0 || n>65536 {break}
        let Ok(msg)=serde_json::from_str::<Value>(&line) else {continue};
        let Some(id)=msg.get("id") else {continue};
        let params=&msg["params"];
        let mut response=json!({"jsonrpc":"2.0","id":id});
        match msg["method"].as_str().unwrap_or("") {
            "initialize"=>response["result"]=json!({"protocolVersion":params["protocolVersion"],
                "serverInfo":{"name":"accora","version":env!("CARGO_PKG_VERSION")},"capabilities":{"tools":{}}}),
            "ping"=>response["result"]=json!({}),
            "tools/list"=>response["result"]=tools(),
            "tools/call"=>{
                let result=reader().and_then(|r|{
                    if initial.root!=r.root {return Err("Project changed".into())}
                    r.call(params["name"].as_str().unwrap_or(""),&params["arguments"])
                });
                let failed=result.is_err();
                let text=result.unwrap_or_else(|_|"File unavailable or outside allowed project scope.".into());
                response["result"]=json!({"isError":failed,"content":[{"type":"text","text":text}]});
            }
            _=>response["error"]=json!({"code":-32601,"message":"Unknown method"}),
        }
        writeln!(output,"{response}").map_err(err)?;
        output.flush().map_err(err)?;
    }
    Ok(())
}

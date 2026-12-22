use crate::{commands, data::*, jobs::{self, Request}, providers::{codex_quota, Reply}};
use rusqlite::Connection;
use serde_json::{json, Value};
use std::{env, path::Path};

fn memory() -> Connection {
    database(Path::new(":memory:")).unwrap()
}

#[test]
fn closing_a_managed_job_ends_its_process() {
    use std::{os::windows::process::CommandExt, process::{Command, Stdio}};
    let mut cmd = Command::new(crate::providers::system("cmd.exe"));
    cmd.args(["/d", "/q"]).creation_flags(crate::providers::HIDDEN)
        .stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
    let (owner, mut child) = crate::process::spawn(&mut cmd).unwrap();
    assert!(crate::process::usage(&owner).unwrap()["cpu_ms"].is_number());
    assert!(child.try_wait().unwrap().is_none());
    drop(owner);
    for _ in 0..100 {
        if child.try_wait().unwrap().is_some() { return; }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let _ = child.kill();
    panic!("Windows job did not stop its process");
}

fn account(id: u64, used: f64, hours: u64) -> Profile {
    let t = now();
    Profile {
        id, provider: "Codex".into(), name: format!("worker{id}"), automatic: true,
        quota: Quota {
            observed: t,
            short: Some(Limit { used: 20., reset: t + 3600 }),
            weekly: Some(Limit { used, reset: t + hours * 3600 }),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn config() -> Config {
    Config {
        profiles: vec![account(1, 50., 3), account(2, 65., 48), account(3, 45., 48)],
        projects: vec![Project {
            id: 4, name: "Sample Lab".into(),
            path: env::current_dir().unwrap().display().to_string(),
            roles: vec![Role { name: "Geliştirici".into(), provider: "Codex".into(),
                               profile: 2, model: "test".into() }],
            ..Default::default()
        }],
        next: 5,
        ..Default::default()
    }
}

#[test]
fn deepseek_requires_explicit_session() {
    let mut c=config();
    c.profiles[0].provider="DeepSeek".into();
    let req=Request{profile:1,..Default::default()};
    assert!(jobs::choose(&c,&c.projects[0],&req,&[]).unwrap_err().contains("DeepSeek"));
    assert!(crate::providers::binary("DeepSeek").is_none());
    assert!(crate::providers::refresh(&memory(),&c.profiles[0]).is_err());
}

#[test]
fn local_model_needs_no_key_and_stays_api_only() {
    let mut c=config();
    c.profiles[0].provider="LMStudio".into();
    let task=Request{profile:1,..Default::default()};
    assert_eq!(jobs::choose(&c,&c.projects[0],&task,&[]).unwrap_err(),crate::providers::LOCAL_ONLY);
    let quick=Request{profile:1,quick:true,..Default::default()};
    assert!(jobs::choose(&c,&c.projects[0],&quick,&[]).is_ok());
    assert!(crate::providers::binary("LMStudio").is_none());
    c.profiles[0].access=Access{read:true,terminal:true,..Default::default()};
    assert!(c.save(&mut memory()).is_err(), "a local model has no terminal");
}

#[test]
fn deepseek_edits_only_listed_files_offline() {
    use std::fs;
    let mut db=memory();
    let mut c=Config::default();
    c.profiles.push(Profile{name:"deep".into(),provider:"DeepSeek".into(),access:Access{read:true,edit:true,..Default::default()},..Default::default()});
    let mut saved=c.clone().save(&mut db).unwrap();
    saved.profiles[0].access.terminal=true;
    assert!(saved.clone().save(&mut db).is_err(), "DeepSeek has no local terminal");

    let root=env::temp_dir().join(format!("accora-deep-{}",std::process::id()));
    fs::create_dir_all(root.join("src")).unwrap();
    let root=root.canonicalize().unwrap();
    fs::write(root.join("src/a.js"),"module.exports = 1;\n").unwrap();
    fs::write(root.join(".env"),"SECRET=1\n").unwrap();
    let text=crate::edits::listed_sources(&root,&["src/a.js".into(),"src/new.js".into()],&[],4096).unwrap();
    assert!(text.contains("--- src/a.js\nmodule.exports = 1;") && text.contains("--- src/new.js (missing)"));
    for bad in [".env","../x.js","package.json"] {
        assert!(crate::edits::listed_sources(&root,&[bad.into()],&[],4096).is_err(),"{bad}");
    }
    assert!(crate::edits::listed_sources(&root,&["src/a.js".into()],&[root.join("src")],4096).is_err());
    assert!(crate::edits::listed_sources(&root,&["src/a.js".into()],&[],8).is_err(), "Size is capped before sending");
    fs::remove_dir_all(&root).unwrap();

    let mut p=saved.profiles[0].clone();
    p.access.terminal=false;
    let q=Project{id:9,path:env::current_dir().unwrap().display().to_string(),allow_edits:true,..Default::default()};
    assert!(p.can_write(&q));
    for req in [Request{edit:true,..Default::default()},Request{edit:true,quick:true,files:vec!["a.js".into()],..Default::default()}] {
        assert!(crate::providers::ask(&p,&q,"",&req,false,&[],||Ok(())).is_err_and(|e|e==crate::providers::DEEPSEEK_ONLY));
    }
}

#[test]
fn tools_are_restricted_before_launch() {
    use std::process::Command;
    let mut cmd=Command::new("codex");
    crate::providers::restrict_tools(&mut cmd,"Codex",false,false).unwrap();
    let args:Vec<_>=cmd.get_args().map(|v|v.to_str().unwrap()).collect();
    for feature in ["shell_tool","apps","hooks","plugins","multi_agent","multi_agent_v2","code_mode"] {
        assert!(args.windows(2).any(|a|a==["--disable",feature]));
    }
    assert!(args.contains(&"mcp_servers={}"));
    assert!(!args.iter().any(|arg|arg.starts_with("service_tier")));
    assert!(crate::providers::restrict_tools(&mut cmd,"DeepSeek",false,false).is_err());
    let mut agy=Command::new("agy");
    crate::providers::restrict_tools(&mut agy,"Gemini",false,true).unwrap();
    let args:Vec<_>=agy.get_args().map(|v|v.to_str().unwrap()).collect();
    assert!(args.windows(2).any(|v|v==["--mode","plan"]));
    let settings:Value=serde_json::from_str(args[args.iter().position(|a|*a=="--settings").unwrap()+1]).unwrap();
    assert!(args.windows(2).any(|v|v==["--agent","accora-quick"]));
    for rule in ["command(*)","mcp(*)","unsandboxed(*)","write_file(*)","read_file(*)"]{
        assert!(settings["permissions"]["deny"].as_array().unwrap().contains(&json!(rule)));
    }
    for (quick,external) in [(false,false),(false,true),(true,false),(true,true)] {
        let mut cmd=Command::new("claude");
        crate::providers::restrict_tools(&mut cmd,"Claude",false,quick).unwrap();
        crate::providers::claude_task(&mut cmd,quick,external,"","Read,Glob,Grep");
        let args:Vec<_>=cmd.get_args().map(|v|v.to_str().unwrap()).collect();
        for flag in ["--restricted","--strict-mcp-config","--disable-slash-commands","dontAsk"]{
            assert!(args.contains(&flag));
        }
        let tools=if quick {""}else{"Read,Glob,Grep"};
        assert!(args.windows(2).any(|a|a==["--tools",tools]));
        assert_eq!(args.contains(&"--no-session-persistence"),quick||external);
        assert_eq!(args.contains(&"--system-prompt"),quick);
    }
}

#[test]
fn claude_edits_natively_within_named_rules() {
    use crate::providers::{claude_rules,native};
    let mut c=config();
    let q=c.projects[0].clone();
    c.profiles[0].provider="Claude".into();
    c.profiles[0].access=Access{read:true,edit:true,..Default::default()};
    let mut req=Request{edit:true,..Default::default()};
    assert!(!native(&c.profiles[0],&q,&req), "Edit could create files without a target list");
    req.files=vec!["src/a.js".into()];
    assert!(native(&c.profiles[0],&q,&req));
    assert!(!native(&c.profiles[1],&q,&req), "Codex keeps the checked patch path");
    c.profiles[0].access.create=true;
    req.files.clear();
    assert!(native(&c.profiles[0],&q,&req));

    let (tools,rules)=claude_rules(false,&["src/a.js".into()],"node test.cjs",&["sub".into()],false);
    assert_eq!(tools,"Read,Glob,Grep,Edit,PowerShell");
    let has=|rules:&Value,k:&str,r:&str|rules[k].as_array().unwrap().contains(&json!(r));
    assert!(has(&rules,"allow","Edit(./src/a.js)") && has(&rules,"allow","PowerShell(node test.cjs)"));
    assert!(!has(&rules,"allow","Edit(./**)") && !rules["allow"].to_string().contains("Write"));
    for rule in ["Read(./.env*)","Edit(./package.json)","Edit(./**/Cargo.toml)","Edit(./sub/**)","Write(./**/*.key)","Edit(./.git/**)"] {
        assert!(has(&rules,"deny",rule),"{rule}");
    }
    let (tools,rules)=claude_rules(true,&[],"",&[],false);
    assert_eq!(tools,"Read,Glob,Grep,Edit,Write");
    assert!(rules["allow"].as_array().unwrap().contains(&json!("Write(./**)")));
    assert!(!rules["allow"].to_string().contains("PowerShell"));

    // Wide authority: any command but risky ones; installs may change manifests; secrets stay closed.
    let (tools,rules)=claude_rules(false,&["src/a.js".into()],"",&[],true);
    assert_eq!(tools,"Read,Glob,Grep,Edit,PowerShell");
    assert!(has(&rules,"allow","PowerShell") && !has(&rules,"deny","Edit(./package.json)"));
    for rule in ["PowerShell(Remove-Item *)","PowerShell(git push *)","PowerShell(git commit)","Read(./.env*)","Write(./.git/**)"] {
        assert!(has(&rules,"deny",rule),"{rule}");
    }
    let check=crate::providers::checker_rules("Claude","node test.cjs");
    assert!(has(&check,"allow","PowerShell(node test.cjs)") && has(&check,"allow","PowerShell(git status)"));
    assert!(has(&check,"deny","Edit") && has(&check,"deny","Write") && has(&check,"deny","Read(./**/.env*)"));
    let check=crate::providers::checker_rules("Gemini","");
    assert_eq!(check["permissions"]["allow"],json!(["command(git status)","command(git diff)"]));
    assert!(check["permissions"]["deny"].as_array().unwrap().contains(&json!("write_file(*)")));
    let mut wide=q.clone();
    wide.wide=true;
    assert!(native(&c.profiles[1],&wide,&Request{edit:true,..Default::default()})==c.profiles[1].rights(&wide).edit);
    let mut reply=Reply::default();
    reply.parse(&json!({"type":"item.completed","item":{"type":"file_change","status":"completed","changes":[{"path":"C:\\p\\x.js","kind":"update"}]}}));
    reply.parse(&json!({"type":"item.completed","item":{"type":"file_change","status":"failed","changes":[{"path":"C:\\p\\y.js"}]}}));
    assert_eq!(reply.written,vec!["C:\\p\\x.js".to_string()]);

    for (cmd,ok) in [("","yes"),("node test.cjs","yes"),("cargo test --offline","yes"),("npm install x",""),
                     ("npx vitest",""),("node a.js; curl x",""),("node a.js && x",""),("node $(x)","")] {
        assert_eq!(test_command(cmd),!ok.is_empty(),"{cmd}");
    }

    let mut reply=Reply::default();
    reply.parse(&json!({"type":"assistant","message":{"content":[
        {"type":"tool_use","name":"Edit","id":"e1","input":{"file_path":"C:\\p\\a.js"}},
        {"type":"tool_use","name":"Write","id":"w1","input":{"file_path":"C:\\p\\b.js"}}]}}));
    reply.parse(&json!({"type":"user","message":{"content":[
        {"type":"tool_result","tool_use_id":"e1","content":"updated"},
        {"type":"tool_result","tool_use_id":"w1","is_error":true,"content":"denied"}]}}));
    assert_eq!(reply.written,vec!["C:\\p\\a.js".to_string()]);
}

#[test]
fn gemini_edits_only_listed_paths() {
    use crate::providers::{gemini_rules,native};
    let mut c=config();
    let q=c.projects[0].clone();
    c.profiles[0].provider="Gemini".into();
    c.profiles[0].access=Access{read:true,edit:true,create:true,..Default::default()};
    let mut req=Request{edit:true,..Default::default()};
    assert!(!native(&c.profiles[0],&q,&req), "Gemini rules cannot cover a whole project");
    req.files=vec!["src/a.js".into()];
    assert!(native(&c.profiles[0],&q,&req));
    req.files=vec!["src/a).js".into()];
    assert!(!native(&c.profiles[0],&q,&req), "Parentheses could end a rule early");

    let rules=gemini_rules(std::path::Path::new("C:\\Work\\app"),&["src/a.js".into()],"node test.cjs",false);
    let allow=rules["permissions"]["allow"].as_array().unwrap();
    assert_eq!(allow,&vec![json!("write_file(/Work/app/src/a.js)"),json!("command(node test.cjs)")]);
    assert!(rules["permissions"]["deny"].as_array().unwrap().contains(&json!("unsandboxed(*)")));
    assert_eq!(rules["allowNonWorkspaceAccess"],false);
    let rules=gemini_rules(std::path::Path::new("C:\\Work\\app"),&["src/a.js".into()],"node test.cjs",true);
    assert_eq!(rules["permissions"]["allow"][1],"command(*)");
    let risky=rules["permissions"]["deny"].as_array().unwrap().last().unwrap().as_str().unwrap().to_string();
    assert!(risky.starts_with(r"command(regex:(?i).*\b(Remove-Item|") && risky.contains(r"git\s+push"));

    let mut reply=Reply::default();
    let step=|state:&str,tool:&str,path:&str|json!({"event":"step_update","step_update":{"state":state,"step_type":"tool",
        "tool_name":tool,"tool_info":{"name":tool,"parameters":{"Path":path}}}});
    reply.parse(&step("DONE","read_file","C:\\p\\r.js"));
    reply.parse(&step("DONE","edit_file","C:\\p\\a.js"));
    reply.parse(&step("ERROR","write_file","C:\\p\\c.js"));
    reply.parse(&json!({"event":"step_update","step_update":{"state":"DONE","step_type":"tool","tool_name":"write_file",
        "tool_info":{"parameters":{"Path":"C:\\p\\d.js"},"error":{"type":"TOOL_ERROR"}}}}));
    reply.parse(&json!({"event":"result","result":{"status":"SUCCESS","response":"","denied_actions":[{"action":"command"}],"usage":{}}}));
    assert_eq!(reply.written,vec!["C:\\p\\a.js".to_string()]);
    assert_eq!(reply.text,"Reddedilen işlem: command");
    let mut reply=Reply::default();
    reply.parse(&json!({"event":"step_update","step_update":{"state":"ERROR","step_type":"tool","tool_name":"run_command",
        "tool_info":{"parameters":{"CommandLine":"git diff"},"error":{"message":"permission check failed for command"}}}}));
    reply.parse(&json!({"event":"result","result":{"status":"SUCCESS","response":"","denied_actions":[{"action":"command"}],"usage":{}}}));
    assert_eq!(reply.text,"Reddedilen işlem: run_command git diff");
}

#[test]
fn google_quota_uses_only_gemini_buckets(){
    let db=memory();
    let mut data=json!({"status":"SUCCESS","command":{"name":"usage","data":{"groups":[
        {"buckets":[{"id":"gemini-weekly","remaining_fraction":0.25,"reset_time":"2099-11-10T10:00:00Z"},
                    {"id":"gemini-5h","remaining_fraction":1.0}]},
        {"buckets":[{"id":"3p-weekly","remaining_fraction":1.0}]}
    ]}}});
    let mut c=config();
    let p=&mut c.profiles[0];
    p.provider="Gemini".into();
    p.quota=crate::providers::gemini_quota(&db,&data).unwrap();
    assert_eq!(p.quota.short.as_ref().unwrap().used,0.);
    assert_eq!(p.quota.weekly.as_ref().unwrap().used,75.);
    assert_eq!(recommend(&c,4,"Gemini",&[],now()).unwrap().id,1);
    data["command"]["data"]["groups"][0]["buckets"][1]["remaining_fraction"]=json!(1.1);
    c.profiles[0].quota=crate::providers::gemini_quota(&db,&data).unwrap();
    assert!(recommend(&c,4,"Gemini",&[],now()).is_none());
    data["command"]["data"]["groups"][0]["buckets"][0]["reset_time"]=json!("2000-01-01T00:00:00Z");
    assert!(crate::providers::gemini_quota(&db,&data).is_err());
}

#[test]
fn google_stream_counts_cache_once(){
    let mut r=Reply::default();
    r.parse(&json!({"event":"result","result":{"status":"SUCCESS","response":"ok","conversation_id":"ab12",
        "usage":{"input_tokens":101,"cache_read_tokens":80,"output_tokens":10}}}));
    assert_eq!((r.input,r.cache_read,r.output,r.tokens()),(101,80,10,111));
    assert_eq!((r.text.as_str(),r.session.as_str()),("ok","ab12"));
    r.parse(&json!({"event":"result","result":{"status":"SUCCESS","usage":{"input_tokens":22480,
        "output_tokens":7249,"cache_read_tokens":29625,"thinking_tokens":6582}}}));
    assert_eq!((r.input,r.cache_read,r.thinking,r.tokens()),(22480,29625,6582,29729));
    r.parse(&json!({"event":"result","result":{"status":"SUCCESS","usage":{"input_tokens":10,
        "output_tokens":5,"cache_read_tokens":25,"thinking_tokens":2,"total_tokens":40}}}));
    assert_eq!(r.tokens(),40);
}

#[test]
fn budget_counts_completed_steps_once_and_blocks_large_requests(){
    let step=|id,state|json!({"event":"step_update","step_update":{"step_index":id,"state":state,
        "usage":{"input_tokens":30,"output_tokens":20,"total_tokens":50}}});
    let mut meter=crate::providers::Meter::default();
    assert!(!meter.reached(&step(1,"RUNNING"),50));
    assert!(!meter.reached(&step(1,"DONE"),100));
    assert!(!meter.reached(&step(1,"DONE"),100));
    assert!(meter.reached(&step(2,"DONE"),100));
    let mut db=memory();
    config().write(&db).unwrap();
    let mut task=Request{project:4,profile:1,prompt:"test".into(),budget:3,..Default::default()};
    assert!(jobs::run(&mut db,task,false).unwrap_err().contains("bütçesi"));
    task=Request{project:4,profile:2,manager:1,prompt:"test".into(),budget:7,..Default::default()};
    assert!(jobs::run(&mut db,task,false).unwrap_err().contains("bütçesi"));
    assert_eq!(jobs::status(&db,4).unwrap(),json!([]));
}

#[test]
fn selected_source_never_falls_back_to_repo_access(){
    let mut task=Request{profile:1,..Default::default()};
    let args=["--effort","low","--budget","12000","--focus","src/main.rs:1-3","worker","--budget","9"].map(String::from);
    let tail=commands::task_options(&args,&mut task).unwrap();
    assert_eq!(tail,["worker","--budget","9"]);
    assert!(task.isolated() && task.budget==12000);
    let mut cfg=config();
    let valid=|c:&Config,t:&Request|jobs::choose(c,&c.projects[0],t,&[]).is_ok();
    assert!(!valid(&cfg,&task));
    cfg.profiles[0].provider="Gemini".into();
    assert!(valid(&cfg,&task));
    task.effort="--agent".into();
    assert!(!valid(&cfg,&task));
    let root=env::current_dir().unwrap();
    let text=crate::scope::excerpts(&root,&task.focus).unwrap();
    assert!(text.contains("3 mod checks;") && !text.contains("mod data;"));
    for item in ["../outside.rs:1-2","C:/x.py:foo",".env:1-3","src/main.rs:1-1001","src/main.rs:999-1000","src/main.rs:main"]{
        assert!(crate::scope::excerpts(&root,&[item.into()]).is_err());
    }
}

#[test]
fn fast_is_opt_in_and_keeps_restrictions(){
    let old:Profile=serde_json::from_value(json!({"provider":"Claude"})).unwrap();
    assert!(!old.fast);
    for provider in ["Claude","Codex"] {
        let mut cmd=std::process::Command::new("test");
        crate::providers::restrict_tools(&mut cmd,provider,true,false).unwrap();
        let args:Vec<_>=cmd.get_args().map(|s|s.to_str().unwrap()).collect();
        if provider=="Claude" {
            assert!(args.contains(&"--restricted"));
            let cfg:Value=serde_json::from_str(args[args.iter().position(|a|*a=="--settings").unwrap()+1]).unwrap();
            assert_eq!(cfg["fastMode"],true);
            assert_eq!(cfg["disableAllHooks"],true);
        }else{
            assert!(args.contains(&"service_tier=\"fast\""));
            assert!(args.contains(&"shell_tool"));
        }
    }
}

#[test]
fn local_math_requires_an_exact_safe_expression(){
    for (prompt,value) in [(" 17 × 23 ","391"),("27 / 3","9"),("5--2","7"),("8+9?","17")]{
        assert_eq!(jobs::local_answer(prompt).as_deref(),Some(value));
    }
    for prompt in ["3/0","2/3","0x10","3*5+2","check 3*4","12+3;dir","9223372036854775807+1"]{
        assert_eq!(jobs::local_answer(prompt),None);
    }
}

#[test]
fn quick_never_resumes_or_falls_back_to_a_project_task() {
    let mut c=config();
    let mut req=Request{profile:1,quick:true,..Default::default()};
    let valid=|c:&Config,r:&Request|jobs::choose(c,&c.projects[0],r,&[]).is_ok();
    assert!(!valid(&c,&req));
    c.profiles[0].provider="Gemini".into();
    assert!(valid(&c,&req));
    c.profiles[0].provider="Claude".into();
    assert!(valid(&c,&req));
    req.edit=true;
    assert!(!valid(&c,&req));
    req.edit=false;
    req.session="abc".into();
    assert!(!valid(&c,&req));
}

#[test]
fn manager_cannot_change_scope_or_replace_the_original_task() {
    let mut task=Request{project:4,manager:1,profile:2,quick:true,prompt:"17 × 23".into(),..Default::default()};
    let route=jobs::manager_request(&task).unwrap();
    assert!(route.quick && route.manager==0 && route.profile==1 && !route.edit);
    for invalid in ["STOP","391","FOCUS src/","SEND\nrun another task"] {
        assert!(jobs::delegate(&mut task,invalid).is_err());
    }
    jobs::delegate(&mut task,"SEND").unwrap();
    assert_eq!(task.prompt,"17 × 23");
    task.quick=false;
    let original=format!("Start {} end","ğ🦀".repeat(10000));
    task.prompt=original.clone();
    let route=jobs::manager_request(&task).unwrap();
    assert!(route.quick && route.prompt.len()<4200 && route.prompt.starts_with("Start") && route.prompt.ends_with("end"));
    assert!(jobs::delegate(&mut task,"FOCUS src\nedit").is_err());
    jobs::delegate(&mut task,"FOCUS src/lib.rs").unwrap();
    assert!(task.prompt.ends_with(&original) && task.prompt.contains("src/lib.rs"));
    assert!(!task.edit && task.profile==2);
}

#[test]
fn managed_tasks_check_both_profiles_before_spending() {
    let mut db=memory();
    let mut cfg=config();
    cfg.profiles[0].provider="Claude".into();
    cfg.profiles[1].provider="Gemini".into();
    cfg.profiles[1].project=5;
    cfg.write(&db).unwrap();
    let task=||Request{project:4,manager:1,profile:2,quick:true,prompt:"17 × 23".into(),..Default::default()};
    for invalid in [Request{manager:2,..task()},Request{edit:true,..task()},Request{session:"abc".into(),..task()},Request{role:"test".into(),..task()}] {
        assert!(jobs::manager_request(&invalid).is_err());
    }
    assert!(jobs::run(&mut db,task(),false).unwrap_err().contains("kapalı"));
    cfg.profiles[1].project=0;
    cfg.profiles[1].quota.weekly.as_mut().unwrap().used=100.;
    cfg.write(&db).unwrap();
    assert!(jobs::run(&mut db,task(),false).unwrap_err().contains("kotası"));
    cfg.profiles[0].project=5;
    cfg.write(&db).unwrap();
    assert!(jobs::run(&mut db,task(),false).unwrap_err().contains("kapalı"));
    assert_eq!(jobs::status(&db,4).unwrap(),json!([]));
}

#[test]
fn prefers_near_weekly_reset_without_spending_the_reserve() {
    let mut c = config();
    let best = |c: &Config| recommend(c, 4, "Codex", &[], now()).map(|p| p.id);
    assert_eq!(best(&c), Some(1));
    c.profiles[0].quota.short.as_mut().unwrap().used = 90.;
    assert_eq!(best(&c), Some(3));
    c.profiles[2].automatic = false;
    assert_eq!(best(&c), Some(2));
    c.profiles[1].project = 5;
    assert_eq!(best(&c), None);
}

#[test]
fn stale_expired_and_unknown_windows_are_never_guessed() {
    let mut c = config();
    c.profiles[0].quota.observed -= 901;
    c.profiles[1].quota.short = None;
    c.profiles[2].quota.weekly.as_mut().unwrap().reset = now();
    assert!(recommend(&c, 4, "Codex", &[], now()).is_none());
}

#[test]
fn pinned_means_no_fallback_even_when_busy_or_exhausted() {
    let mut c = config();
    let mut req = Request { role: "Geliştirici".into(), ..Default::default() };
    let choose = |c: &Config, r: &Request, busy: &[(u64,u64)]| {
        jobs::choose(c, &c.projects[0], r, busy).map(|(a,model)| (a.id,model))
    };
    assert_eq!(choose(&c, &req, &[]).unwrap(), (2, "test".into()));
    assert!(choose(&c, &req, &[(4,2)]).is_err());
    assert!(choose(&c, &req, &[(4,1),(4,3)]).is_err());
    req.profile = 1;
    assert!(choose(&c, &req, &[]).is_err());
    req.profile = 0;
    c.profiles[1].quota.weekly.as_mut().unwrap().used = 100.;
    assert!(choose(&c, &req, &[]).is_err());
    c.projects[0].roles[0].profile = 0;
    req.profile = 3;
    assert!(choose(&c, &req, &[]).is_err());
}

#[test]
fn edits_need_both_grants_and_explicit_assignment() {
    for provider in ["Codex","Claude","Gemini"] {
        let mut c=config();
        c.profiles[0].provider=provider.into();
        let mut req=Request{profile:1,edit:true,..Default::default()};
        let allowed=|c:&Config,r:&Request| jobs::choose(c,&c.projects[0],r,&[]).is_ok();
        assert!(!allowed(&c,&req));
        c.projects[0].allow_edits=true;
        assert!(!allowed(&c,&req));
        c.profiles[0].access.edit=true;
        assert!(allowed(&c,&req));
        c.profiles[0].access.read=false;
        assert!(!allowed(&c,&req));
        c.profiles[0].access=Access{create:true,..Default::default()};
        assert!(allowed(&c,&req));
        req.session="bad".into();
        assert!(!allowed(&c,&req));
        req.session.clear();
        req.quick=true;
        assert!(!allowed(&c,&req));
        req.quick=false;
        req.role="Geliştirici".into();
        assert!(!allowed(&c,&req));
    }
    let mut task=Request{manager:1,profile:2,edit:true,prompt:"update".into(),..Default::default()};
    let manager=jobs::manager_request(&task).unwrap();
    assert!(manager.quick && !manager.edit);
    jobs::delegate(&mut task,"FOCUS src").unwrap();
    assert!(task.edit && !task.prompt.contains("Read-only review"));
}

#[test]
fn reader_requires_project_and_profile_grants(){
    use crate::reader::Reader;
    let mut cfg=config();
    assert!(Reader::authorized(&cfg,1,4,"local").is_err());
    assert!(Reader::authorized(&cfg,1,4,"terminal").is_err());
    cfg.external=true;
    cfg.projects[0].external=true;
    assert!(Reader::authorized(&cfg,1,4,"local").is_ok());
    cfg.profiles[0].access.read=false;
    assert!(Reader::authorized(&cfg,1,4,"local").is_err());
    assert!(Reader::authorized(&cfg,1,4,"desktop").is_err());
    cfg.profiles[0].access.read=true;
    cfg.profiles[0].project=8;
    assert!(Reader::authorized(&cfg,1,4,"local").is_err());
    assert!(crate::reader::configure(&mut std::process::Command::new("codex"),&cfg.profiles[0],&cfg.projects[0],"local").is_err());
}

#[test]
fn delegated_context_is_stateless_and_keeps_tools(){
    let mut req=Request::default();
    assert!(req.compact(true) && !req.compact(false));
    req.edit=true;
    assert!(req.compact(false));
    let args=["--full-context".into(),"--file".into(),"src/a.py".into(),"dev".into(),"task".into()];
    assert_eq!(commands::task_options(&args,&mut req).unwrap(),&args[3..]);
    assert!(!req.compact(true));
    req.full_context=false;
    req.session="abcd".into();
    assert!(!req.compact(true));
    req.session.clear();
    req.quick=true;
    assert!(!req.compact(true));
    let mut cmd=std::process::Command::new("claude");
    crate::providers::claude_task(&mut cmd,false,true,"test","Read,Glob,Grep");
    let args:Vec<_>=cmd.get_args().map(|arg|arg.to_str().unwrap()).collect();
    for pair in [["--system-prompt","test"],["--tools","Read,Glob,Grep"],["--permission-mode","dontAsk"]] {
        assert!(args.windows(2).any(|w|w==pair));
    }
    let mut reply=Reply::default();
    reply.parse(&json!({"type":"item.completed","item":{"type":"mcp_tool_call"}}));
    reply.parse(&json!({"type":"assistant","message":{"content":[{"type":"text"},{"type":"tool_use"}]}}));
    reply.parse(&json!({"type":"turn.completed","usage":{"input_tokens":1000,"cached_input_tokens":950,"output_tokens":33}}));
    assert_eq!((reply.tool_calls,reply.tokens(),reply.input),(Some(2),1033,50));
    let mut google=Reply::default();
    google.parse(&json!({"event":"result","result":{"status":"SUCCESS","usage":{"total_tokens":127}}}));
    assert_eq!(google.tokens(),127);
    assert!(json!(google).get("tool_calls").is_none());
    let mut reads=Reply::default();
    reads.parse(&json!({"type":"assistant","message":{"content":[{"type":"tool_use","name":"Read","id":"r1"}]}}));
    reads.parse(&json!({"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"r1","content":"ç"}]}}));
    reads.parse(&json!({"type":"item.completed","item":{"type":"mcp_tool_call","tool":"read_file","status":"completed","result":{"content":[{"text":"abc"}]}}}));
    assert_eq!((reads.read_calls,reads.read_result_bytes),(2,Some(5)));
}

#[test]
fn checked_file_operations() {
    use std::fs;
    use crate::edits::apply_scoped;
    let apply=|root:&Path,access:Access,text:&str|apply_scoped(root,access,text,&[],&[]);
    let path=env::temp_dir().join(format!("accora-edits-{}",std::process::id()));
    fs::create_dir(&path).unwrap();
    let root=path.canonicalize().unwrap();
    let edit=Access{edit:true,..Default::default()};
    let create=Access{create:true,..Default::default()};
    let both=Access{create:true,..edit};
    let file=root.join("sample.rs");
    let original="let x = 7;\r\nlet y = 7;\r\n";
    fs::write(&file,original).unwrap();
    let mut cfg=config();
    cfg.projects[0].path=path.display().to_string();
    let reader=crate::reader::Reader::authorized(&cfg,1,4,"desktop").unwrap();
    assert_eq!(reader.call("read_file",&json!({"path":"sample.rs","start":2,"lines":1})).unwrap(),"let y = 7;\r\n");
    assert_eq!(reader.call("list_files",&json!({})).unwrap(),"sample.rs\n");
    assert!(reader.call("find_text",&json!({"query":"y = 7"})).unwrap().contains("sample.rs:2:"));
    assert!(reader.call("write_file",&json!({"path":"sample.rs"})).is_err());
    let change=json!({"path":"sample.rs","old":"x = 7","new":"x = 9"});
    let add=json!({"path":"test.ts","new":"let a = 1;"});
    let args=["--file".into(),"src\\sample.rs".into(),"worker".into(),"task".into()];
    let mut request=Request{edit:true,..Default::default()};
    assert_eq!(commands::task_options(&args,&mut request).unwrap(),&args[2..]);
    assert_eq!(request.files,["src/sample.rs"]);
    assert!(commands::task_options(&args,&mut Request::default()).is_err());
    assert!(apply_scoped(&root,both,&json!([change]).to_string(),&["other.rs".into()],&[]).is_err());
    assert!(apply_scoped(&root,both,&json!([change]).to_string(),&[],&[root.clone()]).is_err());
    for name in ["../bad.rs","C:/bad.ts","/bad.ts","sub\\..\\bad.py",".git/config.ts","file:stream.rs",
        "target/test.js","creDentials.json","con.rs","aux.txt","foo/.env","AGENTS.md","file.exe"] {
        assert!(apply(&root,both,&json!([{"path":name,"new":"x"}]).to_string()).is_err());
        assert!(reader.call("read_file",&json!({"path":name})).is_err());
    }
    for ops in [json!([change,add]),json!([{"path":"sample.rs","old":"7","new":"8"}]),
        json!([{"path":"sample.rs","old":"missing","new":"8"}]),json!([{"path":"sample.rs","delete":true}])] {
        assert!(apply(&root,edit,&ops.to_string()).is_err());
    }
    assert!(apply(&root,create,&json!([change]).to_string()).is_err());
    assert!(!root.join("test.ts").exists());
    assert_eq!(fs::read_to_string(&file).unwrap(),original);
    let link=root.join("link.rs");
    fs::hard_link(&file,&link).unwrap();
    assert!(reader.call("read_file",&json!({"path":"link.rs"})).is_err());
    assert!(apply(&root,edit,&json!([change]).to_string()).is_err());
    fs::remove_file(&link).unwrap();
    let names=apply(&root,both,&json!([change,add]).to_string()).unwrap();
    assert_eq!(names,["sample.rs","test.ts"]);
    assert_eq!(fs::read_to_string(&file).unwrap(),"let x = 9;\r\nlet y = 7;\r\n");
    assert_eq!(fs::read_to_string(root.join("test.ts")).unwrap(),"let a = 1;");
    let bundle=reader.call("read_file",&json!({"path":"sample.rs","also":["test.ts","sample.rs"]})).unwrap();
    let files:Value=serde_json::from_str(&bundle).unwrap();
    assert_eq!(files["test.ts"],"let a = 1;");
    assert_eq!(files.as_object().unwrap().len(),2);
    assert!(reader.call("read_file",&json!({"path":"sample.rs","also":["../hidden.ts"]})).is_err());
    assert!(reader.call("read_file",&json!({"path":"sample.rs","also":["a","b","c","d"]})).is_err());
    fs::create_dir(root.join("src")).unwrap();
    let nested=json!([{"path":"src/test.ts","new":"const y=1;"}]);
    apply_scoped(&root,create,&nested.to_string(),&["src/test.ts".into()],&[]).unwrap();
    assert!(reader.call("find_text",&json!({"query":"const y"})).unwrap().contains("src/test.ts:1"));
    cfg.projects.push(Project{id:5,path:path.join("src").display().to_string(),..Default::default()});
    let limited=crate::reader::Reader::authorized(&cfg,1,4,"desktop").unwrap();
    assert!(limited.call("read_file",&json!({"path":"src/test.ts"})).is_err());
    assert!(!limited.call("find_text",&json!({"query":"const y"})).unwrap().contains("src/test.ts"));
    fs::remove_file(root.join("src/test.ts")).unwrap();
    fs::remove_dir(root.join("src")).unwrap();
    assert!(apply(&root,create,&json!([add]).to_string()).is_err());
    fs::remove_file(&file).unwrap();
    fs::remove_file(root.join("test.ts")).unwrap();
    fs::remove_dir(&path).unwrap();
}

#[test]
fn project_and_master_permissions_both_required_including_nested_projects() {
    let mut c = config();
    let dir = env::current_dir().unwrap();
    assert!(c.from_dir(&dir).is_err());
    c.projects[0].external = true;
    assert!(c.from_dir(&dir).is_err());
    c.external = true;
    assert_eq!(c.from_dir(&dir.join("src")).unwrap().id, 4);
    c.projects.push(Project { id: 5, path: dir.join("src").display().to_string(), ..Default::default() });
    assert!(c.from_dir(&dir.join("src")).is_err());
    assert!(c.from_dir(dir.parent().unwrap()).is_err());
    c.profiles[0].project = 5;
    let req = Request { profile: 1, ..Default::default() };
    assert!(jobs::choose(&c, &c.projects[0], &req, &[]).is_err());
}

#[test]
fn sqlite_preserves_ids_and_rejects_stale_edits_and_duplicates() {
    let mut db = memory();
    let mut c = Config::default();
    c.profiles.push(Profile { name: "sample-dev".into(), provider: "Codex".into(), ..Default::default() });
    let mut saved = c.clone().save(&mut db).unwrap();
    assert_eq!(saved.profiles[0].id, 1);
    assert!(c.save(&mut db).is_err());
    saved.profiles.push(Profile { name: " SAMPLE-DEV ".into(), provider: "Claude".into(), ..Default::default() });
    assert!(saved.save(&mut db).is_err());
    assert_eq!(Config::read(&db).unwrap().profiles.len(), 1);
    assert!(same("İş", "iş"));
}

#[test]
fn cache_tokens_are_counted_separately() {
    let db = memory();
    let mut r = Reply::default();
    r.parse(&json!({"type":"turn.completed","usage":{"input_tokens":1000,"cached_input_tokens":990,"output_tokens":10}}));
    jobs::record(&db, 1, &r).unwrap();
    r.parse(&json!({"type":"result","usage":{"input_tokens":5,"output_tokens":3,"cache_read_input_tokens":9,"cache_creation_input_tokens":7}}));
    jobs::record(&db, 1, &r).unwrap();
    assert_eq!(jobs::usage(&db, 1).unwrap(), json!({"input":15,"output":13,"read":999,"write":7}));
    assert_eq!(jobs::usage(&db, 2).unwrap(), Value::Null);
}

#[test]
fn automatic_refresh_is_scoped_and_stops_when_ready(){
    let mut db=memory();
    let mut cfg=config();
    cfg.projects[0].roles[0].profile=0;
    for p in &mut cfg.profiles {p.quota.observed-=901}
    cfg.profiles[0].project=9;
    cfg.write(&db).unwrap();
    let mut calls=vec![];
    let mut task=Request{project:4,role:"Geliştirici".into(),..Default::default()};
    jobs::prepare_quotas(&mut db,&task,false,|_,p|{
        calls.push(p.id);
        Ok(account(p.id,20.,2).quota)
    }).unwrap();
    assert_eq!(calls,[2]);
    jobs::prepare_quotas(&mut db,&task,false,|_,_|panic!("fresh candidate")).unwrap();
    task.profile=3;
    task.role.clear();
    jobs::prepare_quotas(&mut db,&task,false,|_,p|{
        assert_eq!(p.id,3);
        Err("timeout".into())
    }).unwrap();
    jobs::prepare_quotas(&mut db,&task,false,|_,_|panic!("retry loop")).unwrap();
    assert!(Config::read(&db).unwrap().profile(3).unwrap().quota.error.is_some());
    task.profile=1;
    assert!(jobs::prepare_quotas(&mut db,&task,false,|_,_|panic!("denied")).is_err());
}

#[test]
fn codex_prefers_named_quota(){
    let q=codex_quota(&json!({
        "rateLimits":{"primary":{"windowDurationMins":300,"usedPercent":99,"resetsAt":1000}},
        "rateLimitsByLimitId":{"codex":{"primary":{"windowDurationMins":300,"usedPercent":33,"resetsAt":1000}}}
    }));
    assert_eq!(q.short.unwrap().used,33.);
}

#[test]
fn only_known_quota_windows_are_displayed() {
    let q = codex_quota(&json!({
        "primary":{"windowDurationMins":10080,"usedPercent":50,"resetsAt":20000},
        "secondary":{"windowDurationMins":300,"usedPercent":101,"resetsAt":123}
    }));
    assert_eq!(q.weekly.unwrap().used, 50.);
    assert!(q.short.is_none());
}

#[test]
fn cancellation_is_scoped_and_history_never_discards_live_jobs() {
    let db = memory();
    db.execute("INSERT INTO runs VALUES(1,4,1,'running',?1,?1)", [now()]).unwrap();
    assert!(jobs::cancel(&db, 5, 1).is_err());
    jobs::cancel(&db, 4, 1).unwrap();
    trim(&db, 0).unwrap();
    assert_eq!(jobs::status(&db, 4).unwrap()[0]["state"], "stopping");
    assert_eq!(jobs::status(&db, 5).unwrap(), json!([]));
}

#[test]
fn reject_folder_traversal_and_credential_urls_before_any_io() {
    let base = env::current_dir().unwrap().display().to_string();
    assert!(commands::new_folder(&base, "../elsewhere", None).is_err());
    assert!(commands::new_folder(&base, "sample", Some("https://user:pass@host/repo")).is_err());
    assert!(commands::new_folder(&base, "sample", Some("file:///x")).is_err());
}

#[test]
fn claude_usage_distinguishes_zero_partial_and_absent_windows() {
    use crate::providers::claude_quota;
    let db = memory();
    let data = json!({"rate_limits_available":true,"rate_limits":{
        "five_hour":{"utilization":0,"resets_at":null},
        "seven_day":{"utilization":45,"resets_at":"2099-12-22T06:00:00+03:00"}
    }});
    let q = claude_quota(&db, &data).unwrap();
    assert_eq!(q.short.as_ref().unwrap().reset, 0);
    let w = q.weekly.as_ref().unwrap();
    assert_eq!(w.used, 45.);
    let expected: u64 = db.query_row("SELECT unixepoch('2099-12-22 03:00:00')", [], |r|r.get(0)).unwrap();
    assert_eq!(w.reset, expected);
    let mut c = config();
    c.profiles[0].provider = "Claude".into();
    c.profiles[0].quota = q;
    assert_eq!(recommend(&c,4,"Claude",&[],now()).unwrap().id, 1);
    let partial = json!({"rate_limits":{"five_hour":null,"seven_day":{"utilization":1,"resets_at":"2099-12-22T03:00:00.000Z"}}});
    let q = claude_quota(&db, &partial).unwrap();
    assert!(q.short.is_none());
    assert_eq!(q.weekly.unwrap().used, 1.);
    for bad in [json!({"rate_limits":null}),json!({"rate_limits_available":false}),
                json!({"rate_limits":{"five_hour":{"utilization":135,"resets_at":null}}}),
                json!({"rate_limits":{"five_hour":{"utilization":23,"resets_at":"bad"}}})] {
        assert!(claude_quota(&db, &bad).is_err());
    }
}

#[test]
fn four_teams_have_independent_homes_usage_and_failures() {
    let mut db = memory();
    let mut cfg = Config::default();
    for id in 1..=4 {
        let mut p = account(id, 0., 24);
        p.provider = "Claude".into();
        p.id = 0;
        cfg.profiles.push(p);
    }
    let cfg = cfg.save(&mut db).unwrap();
    let mut homes = std::collections::HashSet::new();
    for p in &cfg.profiles {
        assert!(homes.insert(p.home().unwrap()));
        let q = account(p.id, 10.*p.id as f64, 24).quota;
        let saved=jobs::update_quota(&mut db, p.id, Ok(q), true).unwrap();
        assert!(saved.checked>0);
        assert_eq!(json!(saved),json!(Config::read(&db).unwrap().profile(p.id).unwrap().quota));
    }
    jobs::update_quota(&mut db, 1, Err("timeout".into()), false).unwrap();
    let updated = Config::read(&db).unwrap();
    for p in &updated.profiles {
        assert!(p.quota.checked>0);
        assert_eq!(p.quota.weekly.as_ref().unwrap().used,10.*p.id as f64);
        assert_eq!(p.quota.error.is_some(),p.id==1);
    }
    assert_ne!(recommend(&updated, 5,"Claude",&[],now()).unwrap().id,1);
    jobs::update_quota(&mut db, 1, Err("new team".into()), true).unwrap();
    let updated=Config::read(&db).unwrap();
    assert!(updated.profile(1).unwrap().quota.weekly.is_none());
    assert_eq!(updated.profile(4).unwrap().quota.weekly.as_ref().unwrap().used,40.);
}


// The hidden WebView has its own in-memory config and cannot invoke any provider.
#[tauri::command]
fn request(action: String, data: Value, app: tauri::AppHandle,
           db: tauri::State<'_, std::sync::Mutex<Connection>>) -> Result<Value> {
    match action.as_str() {
        "art" => commands::dispatch("art", data),
        "load" => commands::snapshot(&db.lock().unwrap()),
        "save" => {
            let config: Config = serde_json::from_value(data).map_err(err)?;
            let mut conn = db.lock().unwrap();
            config.save(&mut conn)?;
            commands::snapshot(&conn)
        }
        "refresh"|"login" => {
            let mut conn = db.lock().unwrap();
            let id=data["id"].as_u64().unwrap();
            let result=if id==3 {Err("Örnek hata".into())} else {Ok(account(id,10.*id as f64,24).quota)};
            jobs::update_quota(&mut conn,id,result,action=="login")?;
            let mut view=commands::snapshot(&conn)?;
            view["tools"]=json!({"Codex":true,"Claude":true});
            Ok(view)
        }
        "done" => {
            if data != "ok" { eprintln!("UI: {data}"); }
            app.exit(if data == "ok" { 0 } else { 1 });
            Ok(Value::Null)
        }
        _ => Err(action)
    }
}

#[test]
#[ignore = "Runs a hidden Windows WebView2 window"]
fn desktop_smoke() {
    let mut context = tauri::generate_context!();
    let window = &mut context.config_mut().app.windows[0];
    window.visible = false;
    window.incognito = true;
    let app = tauri::Builder::default().any_thread()
        .manage(std::sync::Mutex::new(memory()))
        .invoke_handler(tauri::generate_handler![request])
        .on_page_load(|view, payload| {
            if payload.event() == tauri::webview::PageLoadEvent::Finished {
                view.eval(r#"
                (async()=>{
                    const el=s=>document.querySelector(s)
                    const click=s=>el('[data-action="'+s+'"]').click()
                    const wait=async fn=>{
                        for(let n=0;n<100;n++){
                            if(fn())return
                            await new Promise(resolve=>setTimeout(resolve,50))
                        }
                        throw Error(document.body.innerText)
                    }
                    for(let n=0; !el('[data-action=demo]') && n<50; n++)
                        await new Promise(resolve=>setTimeout(resolve,100))
                    if(!el('[data-action=demo]')) throw Error(document.body.innerText)
                    click('demo')
                    if(document.querySelectorAll('button.item').length!==12) throw Error('overview')
                    if(el('#rows').scrollWidth>el('#rows').clientWidth+1) throw Error('overflow')
                    el('#query').value='sample-dev'
                    el('#query').dispatchEvent(new Event('input'))
                    if(document.querySelectorAll('button.item').length!==1) throw Error('filter')
                    click('details')
                    click('use')
                    if(el('#direct').value!=='1'||!el('#log').innerText.includes('sample-dev')) throw Error('selection')
                    if(el('h1').innerText!=='Sample Lab') throw Error('project')
                    const codex=el('#direct').value
                    click('batch')
                    if(!el('#batch-auto').checked||el('#batch-retry')?.checked)throw Error('auto team defaults')
                    if(!el('#batch-lead')||el('#batch-edit')?.checked)throw Error('batch form')
                    el('#batch-all').click()
                    if(el('#batch-members input[value="'+el('#batch-lead').value+'"]')||document.querySelectorAll('#batch-members input:checked').length<2)throw Error('team choices')
                    el('#batch-text').value='offline'
                    el('#batch-start').click()
                    if(!el('#batch-go')||!el('#modal').innerText.includes('otomatik seçime'))throw Error('batch confirmation')
                    click('close')
                    paintTeam({id:42,started:100,state:'finished',retries:0,total:{tokens:500},finished:1,workers:1,
                      rows:[{profile:7,tokens:200,state:'finished'},{profile:1,tokens:300,answer:'<b id="unsafe">data</b>',state:'finished'}]})
                    if(el('#unsafe')||el('#batch-report tfoot').innerText.indexOf('500')<0)throw Error('team report')
                    click('chat')
                    const selectProfile=id=>{el('#direct').value=id;el('#direct').dispatchEvent(new Event('change'))}
                    selectProfile('7')
                    const key=context().key
                    project().allow_edits=true
                    profile(7).access={read:true,edit:true}
                    profile(11).access={read:true,edit:true}
                    render()
                    if(!el('[data-action=write-task]')||el('[data-action=terminal]'))throw Error('write permission')
                    click('quick')
                    if(!el('[data-action=write-task]').hidden)throw Error('quick writes')
                    if(key===context().key||!context().quick||!el('#log').innerText.includes('bağımsız'))throw Error('quick')
                    click('quick')
                    if(key!==context().key)throw Error('restore chat')
                    selectProfile('11')
                    click('quick')
                    if(!context().quick||context().p.provider!=='Gemini')throw Error('Gemini quick')
                    click('quick')
                    el('#manager').value='7'
                    el('#manager').dispatchEvent(new Event('change'))
                    if(context().manager?.id!==7||context().quick||context().scope!=='auto'||el('#task-scope').hidden||!el('#log').innerText.includes('Sample lead → Sample review'))throw Error('manager')
                    for(const value of ['text','economy','deep','auto']){
                        el('#task-scope').value=value
                        el('#task-scope').dispatchEvent(new Event('change'))
                        if(!el('#focus-label').hidden || (value==='text'?!context().quick:context().scope!==value))throw Error('scope '+value)
                    }
                    el('#task-scope').value='manual'
                    el('#task-scope').dispatchEvent(new Event('change'))
                    if(context().quick||context().p.id!==11)throw Error('review')
                    el('#effort').value='low'
                    el('#budget').value='12000'
                    el('#code-focus').value='src/a.py:run,1-5'
                    el('#code-focus').dispatchEvent(new Event('input'))
                    if(el('#focus-label').hidden||context().focus.length!==1||!el('#stats').innerText.includes('seçili kod'))throw Error('focused review')
                    selectProfile(codex)
                    if(context().manager||el('#manager').value!=='0')throw Error('reset manager')
                    click('team')
                    el('.role').click()
                    click('close')
                    click('profiles')
                    click('add')
                    el('[data-provider=Claude]').click()
                    if(!el('#preview-brand').innerText.includes('Claude')) throw Error('provider')
                    if(el('#access-edit').checked||el('#access-create').checked||!el('#access-read').checked)throw Error('access defaults')
                    el('#access-edit').click()
                    el('#access-read').click()
                    if(!el('#access-create').disabled||el('#access-edit').checked)throw Error('read gate')
                    el('#access-read').click()
                    if(el('#fast').checked||el('#speed').hidden)throw Error('speed opt in')
                    el('#fast').click()
                    const login=el('#login')
                    const help=()=>login.nextElementSibling
                    const hint=()=>document.getElementById(login.getAttribute('aria-describedby'))
                    if(login.disabled||help().textContent!=='?') throw Error('available provider help')
                    help().focus()
                    if(hint().hidden||hint().getBoundingClientRect().width<40) throw Error('keyboard help')
                    help().dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}))
                    if(!hint().hidden) throw Error('dismiss help')
                    state.tools.Claude=false
                    el('[data-provider=Claude]').click()
                    if(!login.disabled||help().textContent!=='!'||!help().classList.contains('warning')) throw Error('missing tool warning')
                    help().dispatchEvent(new MouseEvent('mouseenter'))
                    if(hint().hidden||!hint().textContent.includes('Claude Code CLI')) throw Error('Claude tooltip')
                    login.parentElement.dispatchEvent(new MouseEvent('mouseleave'))
                    if(!hint().hidden) throw Error('mouseleave')
                    el('[data-provider=DeepSeek]').click()
                    if(!el('#auto').disabled||!el('#tip-auto')||!hint().textContent.includes('DeepSeek')) throw Error('unsupported provider')
                    el('[data-provider=Gemini]').click()
                    if(!el('#speed').hidden||el('#fast').checked)throw Error('unsupported speed')
                    if(login.disabled||el('#auto').disabled||!hint().textContent.includes('Antigravity')) throw Error('Google login')
                    state.tools.Gemini=false
                    el('[data-provider=Gemini]').click()
                    if(!login.disabled||!hint().textContent.includes('agy.exe')||el('#auto').disabled)throw Error('Google setup')
                    el('[data-provider=Codex]').click()
                    if(login.disabled||help().textContent!=='?'||document.querySelectorAll('[id=tip-login]').length!==1||el('#tip-auto')) throw Error('stale help')
                    click('settings')
                    if(el('#external').checked) throw Error('external')
                    const sampleProject=cfg.projects[0], grantKey='#grants-'+sampleProject.id
                    el(grantKey).click()
                    const grant=el(grantKey+'-list [data-grant="7"]')
                    grant.value='both'
                    el(grantKey+'-list [data-grant="1"]').value='off'
                    collectGrants(sampleProject)
                    const scoped=allowed(sampleProject.id)
                    if(scoped.some(p=>p.id===1)||!scoped.find(p=>p.id===7)?.access.create||profile(7).access.create)throw Error('scoped profile access')
                    click('leave')
                    await wait(()=>el('#demo').hidden)
                    click('settings')
                    el('#language').value='en'
                    el('#motion').checked=false
                    click('save-settings')
                    await wait(()=>document.documentElement.lang==='en')
                    if(!document.body.classList.contains('still')||el('h1').textContent!=='Settings')throw Error('settings language')
                    click('profiles')
                    click('add')
                    if(el('h1').textContent!=='Add profile'||el('#login').textContent!=='Save and sign in'||!el('#portrait canvas'))throw Error('english add')
                    click('settings')
                    for(const [lang,title,loginText] of [['es','Configuración','Guardar e iniciar sesión'],['de','Einstellungen','Speichern und anmelden'],['fr','Paramètres','Enregistrer et se connecter']]){
                        el('#language').value=lang
                        click('save-settings')
                        await wait(()=>document.documentElement.lang===lang)
                        if(el('h1').textContent!==title||el('#language').value!==lang)throw Error(lang+' settings')
                        click('profiles')
                        click('add')
                        if(el('#login').textContent!==loginText)throw Error(lang+' sign in')
                        click('settings')
                        click('demo')
                        if(document.querySelectorAll('button.item').length!==12||el('#rows').scrollWidth>el('#rows').clientWidth+1)throw Error(lang+' overview')
                        click('leave')
                        await wait(()=>el('#demo').hidden)
                        click('settings')
                    }
                    el('#language').value='tr'
                    el('#motion').checked=true
                    click('save-settings')
                    await wait(()=>document.documentElement.lang==='tr')
                    click('home')
                    click('add')
                    if(document.body.classList.contains('still'))throw Error('motion')
                    blink(el('#portrait canvas'))
                    el('#access-create').click()
                    el('#name').value='sample-dev & <test>'
                    el('#star').click()
                    el('#save-profile').click()
                    await wait(()=>el('button.management'))
                    click('home')
                    click('reload')
                    await wait(()=>!el('[data-action=reload]').disabled)
                    const saved=el('button.item.star')
                    if(!saved||!saved.innerText.includes('sample-dev & <test>')||el('test')) throw Error('save and reload')
                    click('details')
                    click('edit')
                    if(!el('#star').checked||el('#name').value!=='sample-dev & <test>') throw Error('edit')
                    if(!el('#access-create').checked||el('#access-edit').checked)throw Error('profile access persistence')
                    await save(c=>{
                        for(let i=0;i<4;i++)c.profiles.push({provider:'Claude',name:'team '+i})
                        c.profiles.push({provider:'DeepSeek',name:'offline'})
                    })
                    go('home')
                    await queryQuota(2,true)
                    if(!profile(2).quota.checked||profile(4).quota.checked)throw Error('first query')
                    click('refresh-all')
                    await wait(()=>!quotaBusy)
                    if(cfg.profiles.some(p=>Boolean(p.quota.checked)!==supportsQuota(p)))throw Error('quota scope')
                    if(!el('#issue-3')?.textContent.includes('Örnek hata')||!el('#issue-6')||el('#issue-4'))throw Error('missing explanations '+el('#rows').textContent)
                    if(!el('[data-id="5"].item').textContent.includes('%50'))throw Error('other teams')
                    if(el('#rows').scrollWidth>el('#rows').clientWidth+1)throw Error('quota overflow')
                    const q=profile(2).quota
                    const realNow=Date.now, t=unix()
                    if(quotaStatus(profile(2))!=='current'||quotaStatus(profile(3))!=='blocked'||quotaStatus(profile(6))!=='unknown')throw Error('quota colors')
                    q.observed=t
                    q.checked=t-3600
                    if(!stamp(profile(2)).includes(fullTime(t)))throw Error('measurement time')
                    q.short={used:0.2,reset:t+1800}
                    if(!meter(q.short).includes('&lt;1')||!meter({used:99.9,reset:t+30}).includes('&gt;99'))throw Error('false zero or full')
                    Date.now=()=>(t+900)*1000
                    if(quotaIssue(profile(2))||!meter(q.short).includes('15 dk'))throw Error('fresh countdown')
                    Date.now=()=>(t+901)*1000
                    if(quotaStatus(profile(2))!=='old'||!quotaIssue(profile(2)).includes('15 dakika'))throw Error('stale quota')
                    Date.now=()=>(t+1800)*1000
                    if(!meter(q.short).includes('Yenile'))throw Error('expired reset')
                    Date.now=realNow
                    details(6)
                    if(!el('[data-action=login]').disabled||el('[data-action=refresh]')||!el('#quota-summary').textContent.includes('DeepSeek'))throw Error('DeepSeek state')
                    if(el('#deep-key').type!=='password'||!el('[data-action=deep-connect]'))throw Error('API input')
                    el('#deep-key').value='test-only'
                    if(JSON.stringify(cfg).includes('test-only'))throw Error('secret in config')
                    details(2)
                    if(!el('#quota-summary').textContent.includes('Kalan'))throw Error('used and remaining')
                    if(!el('[data-action=refresh]').innerText.includes('Claude'))throw Error('individual refresh')
                    dialogs.close()
                    cfg.projects=[{id:8,name:'Demo',path:'',roles:[]}]
                    state.deepseek={6:'1.00 USD'}
                    go('project',8,6)
                    if(!context().quick||el('#manager')||el('[data-action=terminal]'))throw Error('DeepSeek scope')
                    el('#prompt').value='fixture'
                    await send()
                    if(!el('#deep-send')||!el('#modal-title').textContent.includes('DeepSeek'))throw Error('paid confirmation')
                    dialogs.close()
                    if(el('#prompt').value!=='fixture')throw Error('draft lost')
                    return 'ok'
                })().catch(e=>String(e)+' '+e.stack).then(data=>window.__TAURI__.core.invoke('request',{action:'done',data}))
                "#).unwrap();
            }
        }).build(context).unwrap();
    let handle = app.handle().clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(25));
        handle.exit(2);
    });
    assert_eq!(app.run_return(|_,_| {}), 0);
}

#[test]
fn quota_refresh_does_not_block_an_open_settings_page() {
    let mut db = database(std::path::Path::new(":memory:")).unwrap();
    let mut cfg = Config::default();
    cfg.profiles.push(Profile { id: 1, name: "a".into(), provider: "Codex".into(), ..Default::default() });
    cfg.next = 2;
    cfg.write(&db).unwrap();
    let page = Config::read(&db).unwrap();
    let quota = Quota { weekly: Some(Limit { used: 40.0, reset: 9 }), ..Default::default() };
    jobs::update_quota(&mut db, 1, Ok(quota), false).unwrap();
    let mut edited = page.clone();
    edited.parallel = 6;
    let saved = edited.save(&mut db).unwrap();
    assert_eq!(saved.parallel, 6);
    assert_eq!(saved.profiles[0].quota.weekly.as_ref().unwrap().used, 40.0);
}
#[test]
fn a_full_slot_waits_and_a_spent_failure_is_not_retried() {
    let mut db = database(std::path::Path::new(":memory:")).unwrap();
    let mut calls = 0;
    let v = jobs::run_waiting_for(&mut db, jobs::Request::default(), true, 60, |_, _, _| {
        calls += 1;
        if calls < 2 { Err(jobs::LIMIT.to_string()) } else { Ok(json!({"state":"finished"})) }
    }).unwrap();
    assert_eq!((calls, &v["state"]), (2, &json!("finished")));
    assert!(v["waited"].as_u64().unwrap() >= 1);
    calls = 0;
    let e = jobs::run_waiting_for(&mut db, jobs::Request::default(), true, 60, |_, _, _| {
        calls += 1;
        Err(format!("{} Yönetici: 50 token.", jobs::LIMIT))
    }).unwrap_err();
    assert_eq!(calls, 1);
    assert!(e.ends_with("50 token."));
    let e = jobs::run_waiting_for(&mut db, jobs::Request::default(), true, 0, |_, _, _| Err(jobs::LIMIT.to_string())).unwrap_err();
    assert!(e.starts_with(jobs::LIMIT) && e.contains("beklendi"));
}
#[test]
fn host_checks_see_shell_writes_and_run_the_project_test() {
    let dir = env::temp_dir().join(format!("accora-checks-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("node_modules")).unwrap();
    std::fs::write(dir.join("a.txt"), "one").unwrap();
    let before = crate::checks::fingerprint(&dir);
    std::fs::write(dir.join("a.txt"), "two!").unwrap();
    std::fs::write(dir.join("b.txt"), "new").unwrap();
    std::fs::write(dir.join("node_modules").join("x.js"), "skip").unwrap();
    assert_eq!(crate::checks::changed(&dir, &before), ["a.txt", "b.txt"]);
    let (ok, out) = crate::checks::run_test(&dir, "echo hasat").unwrap();
    assert!(ok && out.contains("hasat"));
    assert!(!crate::checks::run_test(&dir, "exit 3").unwrap().0);
    assert!(crate::checks::free_mb() > 0);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_used_up_account_hands_over_only_to_an_automatic_one() {
    let mut db = memory();
    let mut cfg = Config::default();
    let path = env::current_dir().unwrap().display().to_string();
    cfg.projects.push(Project { id: 9, path, allow_edits: true, ..Default::default() });
    let full = Quota { weekly: Some(Limit { used: 100.0, reset: u64::MAX }), ..Default::default() };
    for (id, provider, automatic, used) in [(1, "Codex", true, 100.0), (2, "Codex", true, 60.0), (3, "Codex", false, 0.0), (4, "Claude", true, 0.0), (5, "Codex", true, 10.0)] {
        let mut p = Profile { id, name: format!("p{id}"), provider: provider.into(), automatic, access: Access { read: true, edit: true, ..Default::default() }, ..Default::default() };
        p.quota = Quota { weekly: Some(Limit { used, reset: u64::MAX }), ..Default::default() };
        cfg.profiles.push(p);
    }
    cfg.profiles[0].quota = full;
    cfg.next = 10;
    cfg.write(&db).unwrap();
    let req = Request { project: 9, profile: 1, edit: true, prompt: "x".into(), ..Default::default() };
    assert_eq!(jobs::spare(&db, &req).unwrap(), Some(5));
    assert!(jobs::exhausted(&mut db, &req, "Seçilen profilin kotası dolu. Görev durduruldu."));
    assert!(!jobs::exhausted(&mut db, &Request { task: 3, ..req.clone() }, "Seçilen profilin kotası dolu. Görev durduruldu."));
    assert!(!jobs::exhausted(&mut db, &req, "Profil bu projeye kapalı."));
}

#[test]
fn the_next_account_learns_which_files_were_written() {
    let dir = env::temp_dir().join(format!("accora-handover-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let db = memory();
    let mut cfg = Config::default();
    cfg.projects.push(Project { id: 9, path: dir.display().to_string(), allow_edits: true, ..Default::default() });
    cfg.next = 10;
    cfg.write(&db).unwrap();
    let since = now();
    let req = Request { project: 9, profile: 1, edit: true, prompt: "x".into(), ..Default::default() };
    assert!(jobs::handover(&db, &req, since).contains("before writing any file"));
    std::fs::write(dir.join("a.js"), "a").unwrap();
    std::fs::write(dir.join("b.js"), "b").unwrap();
    assert!(jobs::handover(&db, &req, since).contains("a.js, b.js"));
    assert!(!jobs::handover(&db, &Request { files: vec!["a.js".into()], ..req.clone() }, since).contains("b.js"));
    assert!(jobs::handover(&db, &Request { edit: false, ..req }, since).is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_calling_agent_gets_a_short_team_result() {
    let mut cfg = Config::default();
    cfg.profiles.push(Profile { id: 1, name: "Plan".into(), ..Default::default() });
    cfg.profiles.push(Profile { id: 2, name: "Yazar".into(), ..Default::default() });
    let files: Vec<String> = (0..77).map(|i| format!("f{i}")).collect();
    let v = serde_json::json!({"state":"finished","total":{"input":40,"output":10,"cache_read":900},"rows":[
        {"profile":1,"state":"finished","before":{"short":1},"elapsed_ms":60000},
        {"profile":2,"state":"finished","task":"iş","answer":"ş".repeat(5000),"changed":files,"plan_steps":["bir"],"step":1,"switched_from":1,"resources":{"cpu_ms":1}},
        {"profile":3,"state":"unused"}]});
    let b = crate::commands::brief(&v, &cfg);
    assert_eq!((b["new_tokens"].as_u64(), b["cached_tokens"].as_u64()), (Some(50), Some(900)));
    assert_eq!(b["workers"].as_array().unwrap().len(), 2);
    assert_eq!((b["workers"][1]["profile"].as_str(), b["workers"][1]["switched_from"].as_str(), b["workers"][1]["changed_count"].as_u64()), (Some("Yazar"), Some("Plan"), Some(77)));
    assert!(b.to_string().len() < 2000 && b["workers"][1]["resources"].is_null());
}

#[test]
fn a_test_that_failed_before_the_change_is_not_repaired() {
    let mut db = memory();
    let mut cfg = Config::default();
    let path = env::current_dir().unwrap().display().to_string();
    cfg.projects.push(Project { id: 9, path, allow_edits: true, test: "exit 1".into(), ..Default::default() });
    cfg.next = 10;
    cfg.write(&db).unwrap();
    let req = Request { project: 9, profile: 1, edit: true, prompt: "x".into(), ..Default::default() };
    let mut v = serde_json::json!({"tokens": 5});
    jobs::test_and_repair(&mut db, &req, &mut v, true).unwrap();
    assert_eq!((v["test"]["passed"].as_bool(), v["test"]["broken_before"].as_bool()), (Some(false), Some(true)));
    assert!(v["repair"].is_null());
    // A new failure still gets the repair round (here it fails, as profile 1 does not exist).
    let mut v = serde_json::json!({"tokens": 5});
    jobs::test_and_repair(&mut db, &req, &mut v, false).unwrap();
    assert!(v["repair"].is_object() && v["test"]["broken_before"].is_null());
}
#[test]
fn the_answering_model_is_recorded() {
    let mut r = Reply::default();
    r.parse(&json!({"type": "system", "subtype": "init", "model": "claude-x"}));
    assert_eq!(r.model, "claude-x");
    r.parse(&json!({"type": "assistant", "message": {"model": "claude-y", "content": []}}));
    assert_eq!(r.model, "claude-y");
    assert_eq!(serde_json::to_value(&r).unwrap()["model"], "claude-y");
}
#[test]
fn a_running_task_shows_the_files_written_so_far() {
    let dir = env::temp_dir().join(format!("accora-written-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let start = crate::data::now();
    assert!(crate::checks::written_since(&dir, start).is_empty());
    std::fs::write(dir.join("main.rs"), "fn main(){}").unwrap();
    assert_eq!(crate::checks::written_since(&dir, start), ["main.rs"]);
    std::fs::remove_dir_all(&dir).unwrap();
}
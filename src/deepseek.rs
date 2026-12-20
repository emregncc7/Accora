//! Session-only DeepSeek credentials. Only balances, plain text and edits to listed files can be requested.
use crate::{data::*,providers::{system,Reply,HIDDEN}};
use serde_json::{json,Value};
use std::{collections::BTreeMap,io::{Read,Write},os::windows::process::CommandExt,
    process::{Command,Stdio},sync::{Mutex,mpsc},thread,time::Duration};

static SESSIONS: Mutex<BTreeMap<u64,(String,String)>>=Mutex::new(BTreeMap::new());
const FAILED:&str="DeepSeek API yanıt vermedi. Anahtarı, bakiyeyi ve bağlantıyı kontrol edin.";
const MISSING:&str="DeepSeek API anahtarını bu oturum için bağlayın.";

pub fn balances(cfg:&Config)->Value {
    let mut sessions=SESSIONS.lock().unwrap();
    sessions.retain(|id,_|cfg.profiles.iter().any(|p|p.id==*id && p.provider=="DeepSeek"));
    let mut result=json!({});
    for (id,(_,balance)) in sessions.iter(){result[id.to_string()]=json!(balance)}
    result
}

fn key(id:u64)->Result<String>{
    SESSIONS.lock().unwrap().get(&id).map(|s|s.0.clone()).ok_or_else(||MISSING.into())
}

pub fn connected(id:u64)->bool {SESSIONS.lock().unwrap().contains_key(&id)}

fn balance(v:&Value)->Result<String>{
    let mut amounts=vec![];
    for b in v["balance_infos"].as_array().ok_or(FAILED)? {
        let currency=b["currency"].as_str().filter(|x|matches!(*x,"USD"|"CNY")).ok_or(FAILED)?;
        let amount=b["total_balance"].as_str().filter(|x|x.len()<=32 && x.parse::<f64>().is_ok_and(f64::is_finite)).ok_or(FAILED)?;
        amounts.push(format!("{amount} {currency}"));
    }
    if amounts.is_empty(){return Err(FAILED.into())}
    Ok(amounts.join(" / "))
}

pub fn session(p:&Profile,action:&str,data:&Value)->Result<()>{
    if p.provider!="DeepSeek"{return Err(MISSING.into())}
    let id=p.id;
    let token=match action{
        "deep-disconnect"=>{SESSIONS.lock().unwrap().remove(&id);return Ok(())},
        "deep-connect"=>data["key"].as_str().ok_or(MISSING)?.trim().to_owned(),
        "deep-balance"=>key(id)?,
        _=>return Err(MISSING.into())
    };
    let amount=balance(&request(&token,None,||Ok(()))?)?;
    let mut sessions=SESSIONS.lock().unwrap();
    if action=="deep-connect" || sessions.get(&id).is_some_and(|s|s.0==token){
        sessions.insert(id,(token,amount));
    }
    Ok(())
}

fn config(token:&str,body:Option<&Value>)->Result<String>{
    if !(12..=256).contains(&token.len()) || !token.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'-'|b'_')){
        return Err(MISSING.into())
    }
    Ok(format!("header = \"Authorization: Bearer {token}\"\n")+&json_body(body)?)
}

/// Quote the entire serialized JSON as one curl config value.
pub(crate) fn json_body(body:Option<&Value>)->Result<String>{
    let Some(v)=body else{return Ok(String::new())};
    let quoted=serde_json::to_string(&v.to_string()).map_err(err)?;
    Ok(format!("header = \"Content-Type: application/json\"\ndata-binary = {quoted}\n"))
}

fn request(token:&str,body:Option<&Value>,check:impl FnMut()->Result<()>)->Result<Value>{
    let input=config(token,body)?;
    let url=if body.is_some(){"https://api.deepseek.com/chat/completions"}else{"https://api.deepseek.com/user/balance"};
    curl(input,"=https",url,if body.is_some(){"120"}else{"20"},FAILED,check)
}

/// Fixed destination, no redirects, retries, user curl configuration or secrets in argv.
pub(crate) fn curl(input:String,proto:&str,url:&str,max_time:&str,failed:&'static str,mut check:impl FnMut()->Result<()>)->Result<Value>{
    let mut cmd=Command::new(system("curl.exe"));
    cmd.env_clear().env("SystemRoot",system("").parent().ok_or(failed)?)
        .args(["-q","--silent","--fail","--proto",proto,"--connect-timeout","10","--max-time",
            max_time,"--max-filesize","1048576","--config","-",url])
        .creation_flags(HIDDEN).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    let (_job,mut child)=crate::process::spawn(&mut cmd).map_err(|_|"Windows curl.exe bulunamadı veya başlatılamadı.")?;
    let mut stdin=child.stdin.take().ok_or(failed)?;
    let out=child.stdout.take().ok_or(failed)?;
    let (tx,rx)=mpsc::channel();
    thread::spawn(move||{
        let reply=stdin.write_all(input.as_bytes());
        drop(stdin);
        let result=reply.ok().and_then(|_|serde_json::from_reader::<_,Value>(out.take(1_048_577)).ok());
        let _=tx.send(result);
    });
    loop{
        match rx.recv_timeout(Duration::from_millis(400)){
            Ok(Some(v)) if child.wait().is_ok_and(|s|s.success())=>return Ok(v),
            Err(mpsc::RecvTimeoutError::Timeout)=>check()?,
            _=>return Err(failed.into())
        }
    }
}

fn response(v:&Value)->Result<Reply>{
    let mut r=Reply::default();
    r.text=v["choices"][0]["message"]["content"].as_str().filter(|s|!s.is_empty()).ok_or(FAILED)?.to_owned();
    let u=&v["usage"];
    let input=u["prompt_tokens"].as_u64().unwrap_or(0);
    r.cache_read=u["prompt_cache_hit_tokens"].as_u64().unwrap_or(0).min(input);
    r.input=input-r.cache_read;
    r.output=u["completion_tokens"].as_u64().unwrap_or(0);
    r.reported_total=u["total_tokens"].as_u64();
    Ok(r)
}

// Text answers stay short. File edits need room for complete JSON changes.
pub fn ask(id:u64,model:&str,prompt:&str,budget:u64,edit:bool,check:impl FnMut()->Result<()>)->Result<Reply>{
    let model=match model {""=>"deepseek-flash","deepseek-flash"|"deepseek-v4-pro"=>model,_=>return Err("Geçersiz model kimliği.".into())};
    let limit=if edit{8192}else{1024};
    let cap=if budget==0{limit}else{budget.saturating_sub(prompt.len() as u64).clamp(1,limit)};
    let body=json!({"model":model,"messages":[{"role":"user","content":prompt}],
        "thinking":{"type":"disabled"},"max_tokens":cap,"stream":false});
    response(&request(&key(id)?,Some(&body),check)?)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn offline_api_contract(){
        let fake="fixture-token-123";
        assert!(config("fixture-token\nurl = x",None).is_err());
        let v=json!({"messages":["\nurl = \"other\"\n\\ test"]});
        let text=config(fake,Some(&v)).unwrap();
        assert_eq!(text.lines().count(),3);
        let raw=text.lines().last().unwrap().strip_prefix("data-binary = ").unwrap();
        assert_eq!(serde_json::from_str::<String>(raw).unwrap(),v.to_string());
        assert_eq!(balance(&json!({"balance_infos":[{"currency":"USD","total_balance":"0.00"}]})).unwrap(),"0.00 USD");
        let reply=response(&json!({"choices":[{"message":{"content":"ok"}}],"usage":{
            "prompt_tokens":60,"prompt_cache_hit_tokens":42,"completion_tokens":5}})).unwrap();
        assert_eq!((reply.input,reply.cache_read,reply.output,reply.tokens()),(18,42,5,65));
        assert!(response(&json!({"error":{"message":"example"}})).is_err());
    }
}

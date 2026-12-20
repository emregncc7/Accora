//! LM Studio's server on this computer. Only plain text and edits to listed files; requests never leave 127.0.0.1.
use crate::{data::*,deepseek::{curl,json_body},providers::Reply};
use serde_json::{json,Value};

const MODELS:&str="http://127.0.0.1:1234/api/v0/models";
const CHAT:&str="http://127.0.0.1:1234/v1/chat/completions";
const FAILED:&str="LM Studio yanıt vermedi. Sunucuyu başlatıp modeli yükleyin (127.0.0.1:1234).";
const NO_MODEL:&str="LM Studio'da yüklü bir dil modeli yok. Önce modeli yükleyin.";
const NOT_LOADED:&str="Seçilen model LM Studio'da yüklü değil.";
const THOUGHT_ONLY:&str="Model token sınırına düşünürken ulaştı. Daha kısa bir soru deneyin.";

/// Use an already loaded model, so LM Studio never loads one with its own placement on demand.
fn loaded(v:&Value,wanted:&str)->Result<String>{
    if wanted.len()>128 || !wanted.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'-'|b'_'|b'.'|b'/'|b'@'|b':')){
        return Err("Geçersiz model kimliği.".into())
    }
    let mut ids=v["data"].as_array().ok_or(FAILED)?.iter()
        .filter(|m|m["state"]=="loaded" && matches!(m["type"].as_str(),Some("llm"|"vlm")))
        .filter_map(|m|m["id"].as_str());
    if wanted.is_empty(){return ids.next().map(str::to_owned).ok_or_else(||NO_MODEL.into())}
    ids.find(|id|*id==wanted).map(str::to_owned).ok_or_else(||NOT_LOADED.into())
}

/// Whether LM Studio answers and has a language model loaded; never loads one.
pub fn ready()->bool {
    curl(String::new(),"=http",MODELS,"5",FAILED,||Ok(())).and_then(|v|loaded(&v,"")).is_ok()
}

fn response(v:&Value)->Result<Reply>{
    let choice=&v["choices"][0];
    let text=choice["message"]["content"].as_str().map(str::trim).unwrap_or("");
    if text.is_empty(){return Err(if choice["finish_reason"]=="length"{THOUGHT_ONLY}else{FAILED}.into())}
    let mut r=Reply::default();
    r.text=text.to_owned();
    let u=&v["usage"];
    r.input=u["prompt_tokens"].as_u64().unwrap_or(0);
    r.output=u["completion_tokens"].as_u64().unwrap_or(0);
    r.reported_total=u["total_tokens"].as_u64();
    Ok(r)
}

// A local model thinks before it answers, so both limits leave room for that.
pub fn ask(model:&str,prompt:&str,budget:u64,edit:bool,mut check:impl FnMut()->Result<()>)->Result<Reply>{
    let model=loaded(&curl(String::new(),"=http",MODELS,"20",FAILED,&mut check)?,model)?;
    let limit=if edit{16384}else{4096};
    let cap=if budget==0{limit}else{budget.saturating_sub(prompt.len() as u64).clamp(1,limit)};
    let body=json!({"model":model,"messages":[{"role":"user","content":prompt}],"max_tokens":cap,"stream":false});
    response(&curl(json_body(Some(&body))?,"=http",CHAT,if edit{"1800"}else{"600"},FAILED,check)?)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn offline_local_contract(){
        let list=json!({"data":[{"id":"embed","type":"embeddings","state":"loaded"},{"id":"qwen","type":"vlm","state":"not-loaded"},
            {"id":"gemma-4","type":"vlm","state":"loaded"}]});
        assert_eq!(loaded(&list,"").unwrap(),"gemma-4");
        assert_eq!(loaded(&list,"gemma-4").unwrap(),"gemma-4");
        assert_eq!(loaded(&list,"qwen").unwrap_err(),NOT_LOADED);
        assert!(loaded(&list,"a b").is_err());
        assert_eq!(loaded(&json!({"data":[]}),"").unwrap_err(),NO_MODEL);
        let reply=response(&json!({"choices":[{"message":{"content":" ok ","reasoning_content":"…"},"finish_reason":"stop"}],
            "usage":{"prompt_tokens":20,"completion_tokens":300,"total_tokens":320}})).unwrap();
        assert_eq!((reply.text.as_str(),reply.input,reply.output,reply.tokens()),("ok",20,300,320));
        assert_eq!(response(&json!({"choices":[{"message":{"content":""},"finish_reason":"length"}]})).err().unwrap(),THOUGHT_ONLY);
    }
}

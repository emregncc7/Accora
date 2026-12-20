#![windows_subsystem = "windows"]

mod checks;
mod commands;
mod data;
mod deepseek;
mod edits;
mod jobs;
mod local;
mod process;
mod registration;
mod providers;
mod reader;
mod scope;
mod tasks;
mod team;

#[cfg(test)]
mod tests;

use serde_json::Value;

#[tauri::command]
async fn request(action:String,data:Value) -> data::Result<Value> {
    tauri::async_runtime::spawn_blocking(move||commands::dispatch(&action,data))
        .await.map_err(data::err)?
}

fn main() {
    let args:Vec<_>=std::env::args().skip(1).collect();
    if args.first().is_some_and(|s|s=="--project-reader") {
        if reader::serve(&args[1..]).is_err(){std::process::exit(1)}
        return
    }
    if !args.is_empty() {
        #[link(name="kernel32")]
        extern "system" { fn AttachConsole(id:u32)->i32; }
        // Attach only for the command-line entry point. Inherited pipes are preserved.
        unsafe { AttachConsole(u32::MAX); }
        match args[0].as_str(){
            "--help"|"-h"|"help"=>println!("{}",commands::HELP),
            "--version"|"-V"=>println!("Accora {}",env!("CARGO_PKG_VERSION")),
            "--text" if args.get(1).is_none_or(|s|!matches!(s.as_str(),"run"|"quick"|"role"|"ask"|"manage"))=>{
                eprintln!("{}",commands::HELP);
                std::process::exit(1)
            }
            _=>match commands::cli(if args[0]=="--text"{&args[1..]}else{&args}){
                Ok(v) if args[0]=="--text"=>println!("{}",v["reply"]["text"].as_str().unwrap_or_default().trim()),
                Ok(Value::String(text))=>println!("{text}"),
                Ok(v)=>println!("{v}"),
                Err(message)=>{eprintln!("{}",serde_json::json!({"error":message}));std::process::exit(1)}
            }
        }
        return
    }
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![request])
        .run(tauri::generate_context!())
        .expect("Accora başlatılamadı");
}

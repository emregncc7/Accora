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
mod skill;

#[cfg(test)]
mod tests;

use serde_json::Value;

#[tauri::command]
async fn request(action:String,data:Value) -> data::Result<Value> {
    tauri::async_runtime::spawn_blocking(move||commands::dispatch(&action,data))
        .await.map_err(data::err)?
}

fn context()->tauri::Context<tauri::Wry> {tauri::generate_context!()}

fn main() {
    let args:Vec<_>=std::env::args().skip(1).collect();
    if args.first().is_some_and(|s|s=="--project-reader") {
        if reader::serve(&args[1..]).is_err(){std::process::exit(1)}
        return
    }
    if !args.is_empty() {
        match args[0].as_str(){
            "--help"|"-h"|"help"=>println!("{}",commands::HELP),
            "--version"|"-V"=>println!("Accora {}",env!("CARGO_PKG_VERSION")),
            _=>match commands::cli(&args){
                Ok(v)=>println!("{v}"),
                Err(message)=>{eprintln!("{}",serde_json::json!({"error":message}));std::process::exit(1)}
            }
        }
        return
    }
    // A console program, so that shells wait for a command and get its result. The window needs no console.
    #[link(name="kernel32")]
    extern "system" { fn FreeConsole()->i32; }
    unsafe { FreeConsole(); }
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![request])
        .run(context())
        .expect("Accora başlatılamadı");
}

//! A short note that lets Claude Desktop and Codex Desktop know Accora. Written only when the user turns it on.
use crate::data::{err,Result};
use std::{env,fs,path::PathBuf};

// Workers have their own provider folders, so only the user's own desktop apps see the note.
fn places()->Vec<PathBuf> {
    let Some(home)=env::var_os("USERPROFILE").map(PathBuf::from) else{return vec![]};
    [".claude",".codex"].iter().map(|d|home.join(d)).filter(|d|d.is_dir()).map(|d|d.join("skills/accora")).collect()
}

pub(crate) fn text(exe:&str)->String {
    let exe=format!("& '{}'",exe.replace('\'',"''"));
    format!(r#"---
name: accora
description: Gives work to the user's other Codex, Claude and Gemini accounts, which are kept as profiles in the Accora app on this computer. Use when the user mentions Accora, its profiles or accounts, or asks to use their other accounts (for example "Accora'daki profilleri kullan", "diğer hesapları kullanabilirsin").
---
# Accora

Accora keeps the user's AI accounts as separate profiles. Each command below runs one task on one account, in the current project folder. You decide what to give to whom; Accora does not plan or split.

Run from the project folder in PowerShell:

```powershell
{exe} profiles
$OutputEncoding=[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)  # keeps non-English letters intact
@'
<task>
'@ | {exe} edit '<profile>' -
@'
<question>
'@ | {exe} run '<profile>' -
```

- `profiles` lists the accounts with their used limits in percent (`used_5h`, `used_week`), whether they are busy, and the models. Prefer free accounts with low use.
- `edit` does the task and writes the files. `run` only reads and answers.
- The account does not see this chat. Write the goal, the files involved, the decisions made and how to check the result.
- Options, before the profile name: `--model <model>`, `--effort low|medium|high|xhigh`, `--file <path>` (repeatable, limits writes).
- To use several accounts at once, start one command for each and give them different files.
- A task can take many minutes. Start it once with your longest timeout, or in the background, and wait for it to end. Do not poll.
- The result is one JSON object: `text`, `changed` (files written), `tokens`. If a limit runs out, Accora continues on another account of the same provider and says so in `switched_from`.
- Do small changes yourself. Check the result the way the project does it, for example with its tests.
- Accora writes its data outside the project and needs the network. In Codex, run it outside the sandbox (ask for approval once for the `accora.exe` prefix).
- In a folder that Accora does not know yet, the first command opens a window where the user approves the folder. Tell them to look for it.
"#)
}

fn current()->Result<String> {
    Ok(text(&env::current_exe().map_err(err)?.to_string_lossy()))
}

/// Whether every installed desktop app has the note for this copy of Accora.
pub fn known()->bool {
    let (list,Ok(text))=(places(),current()) else{return false};
    !list.is_empty() && list.iter().all(|d|fs::read_to_string(d.join("SKILL.md")).is_ok_and(|t|t==text))
}

pub fn set(on:bool)->Result<()> {
    let list=places();
    if on && list.is_empty() {return Err("Bu bilgisayarda Claude veya Codex bulunamadı.".into())}
    for dir in list {
        let file=dir.join("SKILL.md");
        if on {
            fs::create_dir_all(&dir).map_err(err)?;
            fs::write(&file,current()?).map_err(err)?;
        } else if file.is_file() {
            fs::remove_file(&file).map_err(err)?;
            // Removes the folder only when nothing else is in it.
            let _=fs::remove_dir(&dir);
        }
    }
    Ok(())
}

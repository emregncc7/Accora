//! A short note that lets the user's AI apps know Accora. Written only when the user turns it on.
use crate::data::{err,Result};
use std::{env,fs,path::PathBuf};

fn at(folder:&str)->Option<PathBuf> {
    env::var_os("USERPROFILE").map(|h|PathBuf::from(h).join(folder))
}

// Claude Code reads its own folder. Codex, Copilot, OpenCode, Antigravity and Windsurf share the other one.
fn places()->Vec<PathBuf> {
    [at(".agents"),at(".claude").filter(|d|d.is_dir())].into_iter().flatten().map(|d|d.join("skills/accora")).collect()
}

pub(crate) fn text(exe:&str)->String {
    let exe=format!("& '{}'",exe.replace('\'',"''"));
    format!(r#"---
name: accora
description: Gives work to Codex, Claude, Gemini or a local model through the Accora app on this computer, where each is signed in once. Use when the user mentions Accora, its profiles or accounts, or wants another AI or account to do, answer or review something (for example "Accora'ya yaptır", "Accora'daki profilleri kullan", "bunu Codex'e yaptır", "use my local model").
---
# Accora

Accora keeps Codex, Claude, Gemini and local LM Studio models ready as profiles. Each command below runs one task on one account, in the current project folder. You decide what to give to whom; Accora does not plan or split.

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

- `profiles` lists the accounts with their used limits in percent (`used_5h`, `used_week`), whether they are busy, and the models.
- Use exactly the profile the user names. Accounts may be apart on purpose, such as work and personal. If the profile is busy or out of quota, say so or wait; never give its work to another account unless the user allows it. When the user leaves the choice to you, prefer free accounts with low use.
- `edit` does the task and writes the files. `run` only reads and answers.
- The account does not see this chat. Write the goal, the files involved, the decisions made and how to check the result.
- Options, before the profile name: `--model <model>`, `--effort low|medium|high|xhigh`, `--file <path>` (repeatable, limits writes).
- To use several accounts at once, start one command for each and give them different files.
- To wait for a busy profile, add `--wait <minutes>` (up to 480) before its name: the task starts the moment it is free. Run that command in the background. Do not write your own retry loop.
- A task can take many minutes. Start it once with your longest timeout, or in the background, and wait for it to end. Do not poll.
- The result is one JSON object: `text`, `changed` (files written), `tokens`. If a limit runs out, the task stops with an error and Accora does not switch accounts.
- An `LMStudio` profile is a model on this computer and costs no quota. Its `edit` needs `--file` and sees only those files.
- Do small changes yourself. Check the result the way the project does it, for example with its tests.
- Accora writes its data outside the project and needs the network. If your app runs commands in a sandbox (Codex does), run it outside (ask for approval once for the `accora.exe` prefix).
- In a folder that Accora does not know yet, the first command opens a window where the user picks the accounts for this project and what they may do. Tell them to look for it. `profiles` then lists only those accounts; use no others. If the user wants another account here or other rights, run `accounts`: it opens that window again.
- Accounts write only inside the project folder. For files elsewhere, such as the desktop, have them write here and copy the result yourself.
"#)
}

fn current()->Result<String> {
    Ok(text(&env::current_exe().map_err(err)?.to_string_lossy()))
}

/// Whether every place has the note for this copy of Accora.
pub fn known()->bool {
    let (list,Ok(text))=(places(),current()) else{return false};
    !list.is_empty() && list.iter().all(|d|fs::read_to_string(d.join("SKILL.md")).is_ok_and(|t|t==text))
}

pub fn set(on:bool)->Result<()> {
    let list=places();
    // Earlier versions wrote Codex its own copy; Codex would now list both.
    let old=at(".codex/skills/accora");
    for dir in list.iter().chain(&old) {
        let file=dir.join("SKILL.md");
        if on && Some(dir)!=old.as_ref() {
            fs::create_dir_all(dir).map_err(err)?;
            fs::write(&file,current()?).map_err(err)?;
        } else if file.is_file() {
            fs::remove_file(&file).map_err(err)?;
            // Removes the folder only when nothing else is in it.
            let _=fs::remove_dir(dir);
        }
    }
    Ok(())
}

<p align="right">
  <strong>EN</strong> · <a href="README.tr.md">TR</a><br>
  <sub><a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a></sub>
</p>

![Accora](docs/readme-hero.svg)

Keep your work and personal AI accounts apart, and use them from any AI app on your Windows PC. Sign in to Codex, Claude, Gemini or a local LM Studio model once in Accora, see every usage limit on one screen, then just say “have Accora do it” in the app you already use. DeepSeek works too.

[Get started](#get-started) · [Commands](#commands) · [Provider tools](#provider-tools) · [Privacy](#privacy-and-local-control) · [Build from source](#build-from-source)

![Work and personal accounts with their limits on one screen](docs/overview.png)

## Why Accora

- **Work stays on the work account.** A task runs only on the profile it was given to. If that profile is busy or out of quota, Accora says so. It never moves the work to another account.
- **You choose for each project.** Tick the accounts that may work in a folder and what they may do. The others do not exist there.
- **Any app, one door.** Claude Code can hand a review to Codex, Codex can ask Gemini, and all of them can use a model on your own PC.
- **Every limit on one screen.** 5-hour and weekly usage with the time until reset.
- **No brain of its own.** The app you talk to decides who does what. Accora delivers the task and brings back the answer.

## How it works

1. Add a profile for each account you use and sign in once.
2. On the home page, click **Introduce to my apps** once. Accora writes a short note into the `skills` folders that Claude Code, Codex, GitHub Copilot, OpenCode, Antigravity and Windsurf read, and enables local commands.
3. Open a new chat in one of them and say “Have Accora do it” or “Let Codex Work review this through Accora.”
4. The first command in a new folder opens this window. Pick the accounts and what they may do, then approve. The folder becomes a project in Accora.

<p align="center"><img src="docs/picker.png" width="400" alt="Picking the accounts for a project and what they may do"></p>

Several profiles can work at once on different files. To add an account later, say “I want to add an account to this project” and the window opens again. If an account is busy, the app can ask Accora to wait and start the task as soon as it is free.

The app must be able to run commands on your PC. In Claude Desktop, the Code tab can; Chat and Cowork cannot. Tested with Claude Code. Antigravity was tested for finding Accora and listing the accounts. The other apps should work according to their own documentation.

Use only accounts you are entitled to, under each provider’s terms. Accora does not rotate accounts or get around limits.

## Resource use

![Idle desktop memory and a separate CLI call](docs/readme-resources.svg)

With the window open and idle, 7 processes including Microsoft Edge WebView2 used about **177 MB of private memory** (330 MB working set). Accora’s own process accounted for about 5–9 MB of private memory. A separate CLI call used about 9 MB.

Accora has no service, scheduled task or telemetry. Close both the window and CLI and no Accora process remains. Accora keeps its database in a local SQLite file. Idle operation needs no network connection.

## Get started

1. Download the Windows ZIP and `SHA256SUMS.txt` from the [latest release](https://github.com/emregncc7/Accora/releases/latest). The executable is unsigned, so Windows may warn you. Compare the hash with the checksum file before extracting:

   ```powershell
   Get-FileHash .\accora-*-windows-x64.zip -Algorithm SHA256
   ```
2. On Windows x64 with Microsoft Edge WebView2 Runtime, extract the ZIP and run `accora.exe`. No Node.js runtime is required.
3. Accora starts in the language of Windows: English, Deutsch, Español, Français or Türkçe. You can change it in **Settings**. Some CLI, system and provider messages are in Turkish or in their original language.
4. Try **Preview 12 profiles** with fictional accounts and no provider calls. Then select **Add profile**, choose a provider and a name. **Save and sign in** opens the provider’s login flow.

## Commands

Your AI app runs these for you. You can also use them yourself in a project folder, with the full path to `accora.exe`.

| Command | What it does |
| --- | --- |
| `accora profiles` | Lists the accounts allowed here, their limits and whether they are busy |
| `accora run <profile> "<question>"` | Reads the project and answers. Writes nothing |
| `accora edit <profile> "<task>"` | Does the task and writes the files |
| `accora accounts` | Opens the window to change this project’s accounts and rights |
| `accora status` · `accora stop <no>` | Shows or stops tasks |

`edit` and `run` accept `--model`, `--effort` and `--wait <minutes>`. With `edit`, `--file <path>` limits writes to the files you name.

## Provider tools

Install the tools you need yourself, add them to `PATH` and reopen Accora.

| Provider | Tool | Support |
| --- | --- | --- |
| Codex | `codex.exe` | Profiles, quota checks, review and opt-in editing |
| Claude | Claude Code CLI (`claude.exe`) | Profiles, quota checks, review and opt-in editing |
| Gemini | Antigravity CLI (`agy.exe`) | One shared local Google session, quota checks, review and opt-in editing |
| LM Studio | `127.0.0.1:1234` | Local server with a loaded model |
| DeepSeek | Windows `curl.exe` | Paid API, balance, direct questions and edits to listed files |
| Git | `git.exe` | Optional cloning |

**Quotas.** Refresh after sign-in. The overview shows usage. Green means checked within 15 minutes, yellow means stale, red means full quota or failed check, gray means unknown. Other apps can spend quota between checks.

**Tokens.** Counters include only managed calls that report usage. Independent terminals and external apps are excluded. Fast mode can increase usage.

**DeepSeek.** Enter an [API key](https://platform.deepseek.com/) in a saved profile. Connecting checks the balance. Disconnecting or exiting forgets the key. The free chat app excludes [API charges](https://api-docs.deepseek.com/quick_start/pricing/). Select the profile directly and approve each paid message. Live requests with a funded account remain untested.

Questions send only the current text (1,024 output tokens maximum). DeepSeek uses no history. With read and write permission, **Apply to files** sends the full text of listed files only (up to 256 KiB). Accora validates JSON edits and caps replies at 8,192 tokens. The default model is `deepseek-flash`, with `deepseek-v4-pro` optional.

Use `--file` to restrict writes to specific paths. LM Studio requires it for edits.

## Privacy and local control

- Keep `%LOCALAPPDATA%\Accora` private. Archives contain no live configuration. Accora reuses the Windows user’s existing data. SQLite stores settings, project paths, task metadata and usage totals, excluding chat text. Provider tools may retain credentials and history. Removing a profile leaves sessions on disk.
- Sending a task to a provider can share prompts, project identifiers and selected code, even for read-only reviews. Keep secrets out. Sign-in, quota and balance checks, and Git clones can also use the network. Accora has no background quota scheduler.
- Local commands start off. **Introduce to my apps** turns them on, and each new folder still needs your approval. Other processes under the same Windows account can then use that access from approved folders. Separate terminals and third-party apps have independent permissions.
- Accounts write only inside the project folder. Change their rights any time in **Project and permissions**. Editing existing files also requires that right in the profile. Review changes in version control. When accounts may run commands, command filters have limits and Codex can delete project files.

## Build from source

Use stable Rust for Windows x64 MSVC, Microsoft C++ Build Tools, the Windows SDK and WebView2. The script uses the Cargo cache and lockfile. To download missing dependencies on a fresh machine, first run `cargo fetch --locked --target x86_64-pc-windows-msvc`.

```powershell
.\build.cmd test
.\build.cmd release
```

Tests use fixtures and a hidden WebView2 window without provider login. The default output is `target\release\accora.exe`. For portable tools, point `ACCORA_TOOLS` to the root containing `cargo` and `rustup`. Outputs go into its `target` directory.

## License

Accora uses the [MIT License](LICENSE). Include the copyright and license notice with copies or substantial portions. Dependencies retain their own licenses. The Windows ZIP includes third-party notices. Provider tools and accounts are distributed separately from Accora.

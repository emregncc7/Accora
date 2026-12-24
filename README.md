<p align="right">
  <strong>EN</strong> · <a href="README.tr.md">TR</a><br>
  <sub><a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a></sub>
</p>

![Accora](docs/readme-hero.svg)

Keep your work and personal AI accounts apart, and use them from any AI app on your Windows PC. Sign in to Codex, Claude, Gemini or a local LM Studio model once in Accora, see every usage limit on one screen, then just say “have Accora do it” in the app you already use. DeepSeek works too.

[Get started](#get-started) · [Provider tools](#provider-tools) · [Build from source](#build-from-source)

## How it works

1. Add a profile for each AI you use and sign in once.
2. On the home page, click **Introduce to my apps** once. Accora writes a short note into the `skills` folders that Claude Code, Codex, GitHub Copilot, OpenCode, Antigravity and Windsurf read, and enables local commands.
3. In a new chat in any of them, say “Have Accora do it” or “Let Codex review this through Accora.” The app sends file changes with `accora edit` and read-only questions with `accora run`. The first command in a new folder opens a window where you pick the accounts for that project and what they may do; the app sees only those. The app must be able to run commands on your PC, so the Chat and Cowork tabs of Claude Desktop cannot use it; the Code tab can.

A task runs only on the profile it was given to. If that profile is busy or out of quota, Accora says so and never moves the work to another account. You can also limit your work profile to one work project, so it is never used elsewhere. Several profiles can work at once on different files.

## Resource use

![Idle desktop memory and a separate CLI call](docs/readme-resources.svg)

With the window open and idle, 7 processes including Microsoft Edge WebView2 used about **177 MB of private memory** (330 MB working set). Accora’s own process accounted for about 5–9 MB of private memory. A separate CLI call used about 9 MB.

Accora has no service, scheduled task or telemetry. Close both the window and CLI and no Accora process remains. Accora keeps its database in a local SQLite file. Idle operation needs no network connection.

## Get started

Download `accora-0.2.0-windows-x64.zip` and `SHA256SUMS.txt` from **Releases**. The executable is unsigned. Before extracting, compare the PowerShell result with the Windows ZIP entry in a trusted copy of the checksum file.

```powershell
Get-FileHash .\accora-0.2.0-windows-x64.zip -Algorithm SHA256
```

1. On Windows x64 with Microsoft Edge WebView2 Runtime, extract the ZIP and run `accora.exe`. No Node.js runtime is required.
2. The app starts in Turkish. In **Ayarlar → Dil / Language**, choose English, Deutsch, Español, Français or Türkçe and select **Kaydet**. Some CLI, system and provider messages retain their original language.
3. Try **Preview 12 profiles** with fictional accounts and no provider calls. Exit preview, select **Add profile**, choose a provider and enter a unique name. **Save** registers it. **Save and sign in** opens the provider’s login flow.
4. In **Projects → +**, select an existing folder, create an empty subfolder or clone the latest revision of an HTTPS Git repository.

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
- Local CLI access starts off. Enable local commands and the project switch only for trusted folders. Other processes under the same Windows account can then use that access from approved folders. Separate terminals and third-party apps have independent permissions.
- Check desktop access and file writing in **Project and permissions**. Editing also requires profile permission. Settings can grant new projects and profiles full authority, including commands and package installs. Review changes in version control. With wide authority, command filters have limits and Codex can delete project files.

For a read-only review, run this in the approved project folder with your executable path and profile. Use `accora.exe --help` for all commands.

```powershell
accora.exe run sample-dev "Review the date parser"
```

## Build from source

Use stable Rust for Windows x64 MSVC, Microsoft C++ Build Tools, the Windows SDK and WebView2. The script uses the Cargo cache and lockfile. To download missing dependencies on a fresh machine, first run `cargo fetch --locked --target x86_64-pc-windows-msvc`.

```powershell
.\build.cmd test
.\build.cmd release
```

Tests use fixtures and a hidden WebView2 window without provider login. The default output is `target\release\accora.exe`. For portable tools, point `ACCORA_TOOLS` to the root containing `cargo` and `rustup`. Outputs go into its `target` directory.

## License

Accora uses the [MIT License](LICENSE). Include the copyright and license notice with copies or substantial portions. Dependencies retain their own licenses. The Windows ZIP includes third-party notices. Provider tools and accounts are distributed separately from Accora.

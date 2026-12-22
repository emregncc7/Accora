<p align="right">
  <strong>EN</strong> · <a href="README.tr.md">TR</a><br>
  <sub><a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a></sub>
</p>

![Accora](docs/readme-hero.svg)

<p align="center"><strong>Give your agent a goal. Let Accora choose the accounts for the job.</strong></p>

Manage multiple Codex, Claude and Gemini accounts alongside local LM Studio models from one Windows desktop app and one CLI. Accora manages access locally for each project. Pin a role to an account or let Accora choose by available quota.

[Get started](#get-started) · [Provider tools](#provider-tools) · [Build from source](#build-from-source)

## How it works

![Goal, planning and a test after each step](docs/readme-flow.svg)

1. **Send the goal.** Copy the project’s starter text into Codex, Claude Desktop or Antigravity. Your agent sends just the goal with `accora do`.
2. **Plan the work.** Accora’s planner decides how to divide the work, picks accounts and models by quota, and breaks large jobs into small, ordered steps.
3. **Check each step.** Accora runs the project test after every step. It stops a step after 10 minutes without a file write and leaves pre-existing test failures alone.

## Benchmark

**12/12 hidden tests with 60% fewer tokens.** One Codex worker in Accora used 422k tokens against 1.05M for Codex Desktop alone. The worker scored a little lower in code review, 38/60 versus 44/60.

Each setup ran once on the same PC (Ryzen 5 5600, 16 GB RAM) to extend a small browser-based farming game. These results describe that task alone.

Most of these tokens are cached input: the agent sends its whole chat again on every turn. Without the cache, the single worker used 48k new tokens and Codex Desktop 73k. Codex Desktop’s automatic safety review (963k and 773k tokens) is not included. The combined run cost the most because the Desktop agent polled every 30–60 seconds while it waited. `accora do` now returns one short result, and the starter text tells the agent to wait instead.

![Tokens, minutes and review scores by run](docs/readme-bench.svg)

| Run | Time | Tokens | Hidden tests | Code review |
| --- | ---: | ---: | ---: | ---: |
| Accora, one Codex worker | 3.1 min | 422k | 12/12 | 38/60 |
| Accora, automatic team | 6.1 min | 668k | 12/12 | 43/60 |
| Codex Desktop alone | 5.9 min | 1.05M | 12/12 | 44/60 |
| Codex Desktop + Accora | 9.5 min | 2.61M | 12/12 | 44/60 |

### Two follow-ups on the same game

Token counts are in thousands. The review column counts Codex Desktop’s separate review thread.

| Task | Codex Desktop | Review | Accora workers | Time | Tests passed |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stars and save fix | 492 | 237 | 565 | 5 min | 96 |
| Version 3 (10 levels, sound, visuals) | 2,583 | 1,731 | 2,263 | 24 min | 117 |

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
4. In **Projects → +**, select an existing folder, create an empty subfolder or clone the latest revision of an HTTPS Git repository. Open the project and choose a profile. Roles and a manager are optional.

## Provider tools

Install the tools you need yourself, add them to `PATH` and reopen Accora. Each provider controls account, team, model and quota availability.

| Provider | Tool | Support |
| --- | --- | --- |
| Codex | `codex.exe` | Profiles, quota checks, review and opt-in editing |
| Claude | Claude Code CLI (`claude.exe`) | Same features plus an optional manager |
| Gemini | Antigravity CLI (`agy.exe`) | One shared local Google session, quota checks, review and opt-in editing |
| DeepSeek | Windows `curl.exe` | Paid API, balance, direct questions and edits to listed files |
| Git | `git.exe` | Optional cloning |

**Quotas.** Refresh after sign-in. Automatic selection needs recent 5-hour and weekly measurements. Pinned roles keep their accounts. The overview shows usage. Green means checked within 15 minutes, yellow means stale, red means full quota or failed check, gray means unknown. Other apps can spend quota between checks.

**Tokens.** Counters include only managed calls that report usage. Independent terminals and external apps are excluded. Fast mode can increase usage. A step can exceed its budget before reporting.

**DeepSeek.** Enter an [API key](https://platform.deepseek.com/) in a saved profile. Connecting checks the balance. Disconnecting or exiting forgets the key. The free chat app excludes [API charges](https://api-docs.deepseek.com/quick_start/pricing/). Select the profile directly and approve each paid message. Live requests with a funded account remain untested.

Questions send only the current text (1,024 output tokens maximum). DeepSeek uses no history, automatic roles or external CLI delegation. With read and write permission, **Apply to files** sends the full text of listed files only (up to 256 KiB). Accora validates JSON edits and caps replies at 8,192 tokens. The default model is `deepseek-flash`, with `deepseek-v4-pro` optional.

## Privacy and local control

- Keep `%LOCALAPPDATA%\Accora` private. Archives contain no live configuration. Accora reuses the Windows user’s existing data. SQLite stores settings, project paths, task metadata and usage totals, excluding chat text. An unfinished team plan with its task texts stays there so that the job can continue, and is not used after three days. Provider tools may retain credentials and history. Removing a profile leaves sessions on disk.
- Sending a task to a provider can share prompts, project identifiers and selected code, even for read-only reviews. Keep secrets out. Sign-in, quota and balance checks, and Git clones can also use the network. Accora has no background quota scheduler.
- Local CLI access starts off. Enable local commands and the project switch only for trusted folders. Other processes under the same Windows account can then use that access from approved folders. Separate terminals and third-party apps have independent permissions.
- Profiles start read-only. Editing requires profile permission and **Write files** for the project. Target lists restrict writes only. **Wide authority** relaxes safeguards. Gemini loses sandboxing and Codex can delete project files. When such a project has no test command, the planner picks one from common test tools, Accora runs it with your Windows permissions and saves it once it passes. Command filters have limits. Use version control and review changes even after stopping a task.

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

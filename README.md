<p align="center">
  <strong>English</strong> &nbsp; · &nbsp; <a href="README.tr.md">Türkçe</a> &nbsp; · &nbsp; <a href="README.de.md">Deutsch</a> &nbsp; · &nbsp; <a href="README.es.md">Español</a> &nbsp; · &nbsp; <a href="README.fr.md">Français</a>
</p>

![Accora](docs/accora.svg)

<h1 align="center">Accora</h1>
<p align="center"><strong>Choose the right AI account for each project.</strong></p>

Working with separate personal and team accounts? Accora keeps profiles, quota windows and project access together on your Windows desktop. Pick a profile by name or let Accora choose among eligible accounts. You can try the interface with 12 fictional profiles before signing in.

[Get started](#get-started) · [Provider support](#provider-tools) · [Privacy](#privacy-and-local-control) · [Build](#build-from-source) · [License](LICENSE)

| What you want to do | How Accora helps |
| --- | --- |
| Keep work and personal accounts separate | Restrict a profile to a project and pin a role to the right account. |
| Check remaining capacity | Compare 5-hour and weekly usage, reset times and input, output and cache tokens. |
| Review a large codebase | Ask an optional Claude manager to select code for a worker. Choose a narrow scope or specify the exact lines to send. |
| Work from your terminal | Enable commands for one project and use the CLI with the desktop window closed. |

## Get started

In **Releases**, download `accora-0.2.0-windows-x64.zip` and `SHA256SUMS.txt`. The executable is unsigned. In PowerShell, compare the following result with the Windows archive entry in a trusted copy of the checksum file.

```powershell
Get-FileHash .\accora-0.2.0-windows-x64.zip -Algorithm SHA256
```

1. On Windows x64 with Microsoft Edge WebView2 Runtime, extract the Windows ZIP and launch `accora.exe`. No Accora service or Node.js runtime is required.
2. Open **Ayarlar → Dil / Language**, choose English, Deutsch, Español, Français or Türkçe, then select **Kaydet**. The initial language is Turkish. Some CLI, operating system and provider messages remain in their original language.
3. Try **Preview 12 profiles** without calling a provider. Exit the preview to create real profiles.
4. Select **Add profile**, choose a provider and assign a unique name. **Save** registers a profile. **Save and sign in** opens the provider's own login flow.
5. Choose **Projects → +**. Select a folder in place, create an empty subfolder, or clone the latest revision of an HTTPS Git repository. Open the project and choose a profile. Roles and a manager are optional.

### Provider tools

Accora does not install tools. Put the executables you choose to use on PATH and reopen the app. The provider decides which accounts, teams, models and quotas are available.

| Provider | Tool | Support |
| --- | --- | --- |
| Codex | `codex.exe` | Profiles, quota checks, review and opt-in editing |
| Claude | Claude Code CLI, `claude.exe` | Profiles, quota checks, review, opt-in editing and optional manager |
| Gemini | Antigravity CLI, `agy.exe` | One shared local Google session, quota checks, review and opt-in editing |
| DeepSeek | Windows `curl.exe` | Optional paid API, session-only key, balance and direct text questions |
| Git | `git.exe` | Optional for cloning |

Refresh quotas after sign-in. Automatic selection needs both recent quota measurements. A pinned role keeps its account. Fast mode may increase usage. Token counters cover managed calls with reported usage. They exclude independent terminals and external applications. A step can exceed the token budget before usage is reported.

### Quota status and DeepSeek

Green means measured within 15 minutes, yellow means outdated, red means a full quota or a failed check, and gray means missing data. The overview shows **used** percentages. Open a profile to see the remaining percentage too. The countdown runs locally. Other apps can spend quota between checks. Before a managed task, Accora checks stale profiles involved in that task. Automatic roles stop checking as soon as an eligible account is found.

For DeepSeek, save a profile and enter a [DeepSeek API key](https://platform.deepseek.com/) in its details. Connecting checks the balance. Disconnect or exit to forget the key. The free chat app does not cover [API charges](https://api-docs.deepseek.com/quick_start/pricing/). Select the profile directly, then approve each paid message. Only the current text is sent. No files, history, automatic roles or external CLI delegation. The default is `deepseek-flash`, with `deepseek-v4-pro` optional and a 1,024-token output cap. Live DeepSeek requests have not been tested with a funded account.

## Example review

> Check how the date parser handles leap days. Report missing tests without changing files.

Choose a worker in the project terminal. To delegate code selection, add a different Claude profile as the lightweight manager. In automatic scope the manager receives candidate paths and symbol names, then the worker receives selected snippets. Both calls consume tokens. For a known function, manual scope skips discovery.

### File permissions

Under **Profiles → Edit → Profile permissions**, choose read, edit, create and separate terminal access. Only read is enabled by default. Recheck profile grants after upgrading. In **Settings**, enable **Write files** for the project. CLI access also requires local commands and the project-specific switch. Check `profiles` for `access` and `can_write`.

**Send** and `run` stay read-only. Select a specific Claude, Gemini or Codex profile and choose **Apply to files** for a single task. List allowed paths to limit writes, or leave blank for project scope. This list does not restrict reads. From the CLI use `accora.exe edit --file src/app.ts sample-dev "Fix the heading"` or `accora.exe manage --edit --file src/app.ts sample-lead sample-dev "Fix the heading"`. Repeat `--file` for multiple targets. Only the worker proposes edits. The result lists written paths under `changed`.

Accora applies validated changes from read-only provider tools. Up to 24 operations per task, supported UTF-8 source and text files up to 2 MiB each, existing folders only. Existing snippets must match exactly once. Creation cannot overwrite files. No file deletion, hidden paths or links. Inspect changes before running code.

Codex project tasks use a read-only [stdio MCP](https://developers.openai.com/codex/mcp/) reader bundled in Accora. `read_file`, `list_files` and `find_text` work under the selected project. The reader checks profile access on each call, skips nested Accora projects and limits output. It opens no network port and needs no separate installation. Search results can be partial in large directories. Narrow the path when needed. Each tool call may add model input and cached tokens.

Stateless CLI tasks and single-turn edits use shorter base instructions for Codex and Claude. This changes model guidance and can affect quality. Profile permissions and project tools stay the same. Codex can request up to four known paths together with `read_file`. For short direct edits to one existing file up to 4 KiB, Gemini defaults to low effort when no model or effort is specified. Use `accora.exe edit --full-context --file src/app.ts sample-dev "Fix the heading"` to keep the provider defaults. Standard project chats and separate terminals keep their usual settings.

## Register a local project

Enable **Settings → External manager → Allow local commands** and run from the new project root. Drive roots and projects overlapping existing registrations are rejected.

```powershell
accora.exe project check --edit --create --profile sample-dev
accora.exe project add --edit --create --profile sample-dev
accora.exe profiles
```

`check` previews the request. `add` requires a Windows confirmation or an exact single-use approval for the folder, profiles and permissions. `--approved-only` fails without a matching approval and never prompts. Local preapproval uses `project-once.json` in the Accora data directory with a validity window of up to 24 hours. After registration, permissions persist until changed. Local access is shared by processes under the same Windows account.

Read-only by default. Repeat `--profile` to select individual accounts or omit it for all readable, unrestricted Claude, Codex and Gemini profiles. `--edit` respects the profile edit switch. `--create` enables creation only for this project. Manage the allowlist in **Settings → External manager → Profile permissions**. Separate terminals stay off for scoped projects. Repeated registration never expands permissions. Accora controls its own operations only.

## Team tasks and usage

Open **Team task**, pick a manager and up to 24 other project-enabled Claude, Codex or Gemini profiles. Automatic profiles start checked. **Select all** explicitly includes eligible manual profiles too. Check the recipients and Fast settings. Each provider receives the request and relevant prerequisite excerpts.

The manager makes one plan with one assignment per worker. Accora validates dependencies and exclusive file ownership, runs ready tasks in groups up to the parallel limit and skips dependents on failure. No automatic retries, account switches or package installation. Stopping the team preserves completed writes. A finished task still needs review.

```powershell
accora.exe team --all sample-lead "Review error handling and test gaps"
accora.exe team --edit --worker sample-dev --worker sample-review sample-lead "Fix and review the heading"
accora.exe report
accora.exe stop-team 42
```

Read-only by default. With `--edit`, the manager chooses write targets within project and profile grants. New files need creation permission and existing parent folders. `--all` explicitly includes every supported project reader except the manager. `--budget N` splits the remaining budget across each ready group. One step can overshoot. Missing usage stops subsequent budgeted groups. `--full-context` preserves standard provider guidance.

Totals include the manager. Codex cached input is separated. Gemini cache and reasoning can overlap totals. A dash means unavailable. File metrics count observed read-tool text and whole saved files in bytes. Windows job counters cover CPU time, peak committed memory and process I/O including pipes. These figures cannot determine physical disk traffic or billing. With history enabled only the latest team metrics, IDs and states per project persist locally. Prompts, file paths and answers stay out of the saved report.

## Privacy and local control

- Distribution archives contain no live configuration. Launching Accora under an existing Windows account reuses that account's local data.
- Keep `%LOCALAPPDATA%\Accora` private. The SQLite database stores configuration, project paths, task metadata and usage totals. Accora does not write chat text to that database. Provider tools may keep credentials and conversation history in profile directories or their own local storage. Removing a profile from the list keeps provider sessions on disk.
- Accora has no application telemetry or background quota scheduler. Sign-in, quota checks, Git clones and AI requests can contact external services. Prompts, project identifiers and selected code can reach your chosen providers. Avoid sharing secrets. A read-only review still sends data to the model.
- Local CLI access is off by default. Enabling it for a project allows other processes running as the same Windows user to use it from approved folders. Enable editing only for trusted projects. Standalone terminals and third-party applications have independent permissions.
- For a read-only command, enable local access for the project, open PowerShell in the approved folder and run `accora.exe run sample-dev "Review the date parser"` with your own executable path and profile. Use `accora.exe --help` for the full command list.

## Build from source

Use stable Rust for Windows x64 MSVC, Microsoft C++ Build Tools, the Windows SDK and WebView2. The build script uses the existing Cargo cache and lockfile. On a fresh machine, if you choose to download missing dependencies, first run `cargo fetch --locked --target x86_64-pc-windows-msvc`.

```powershell
.\build.cmd test
.\build.cmd release
```

The tests use fixtures and a hidden WebView2 window. No provider login is needed. The default binary path is `target\release\accora.exe`. For a portable toolchain, `ACCORA_TOOLS` may point to a root containing `cargo` and `rustup`. Its `target` directory will hold build outputs.

## License

Accora is available under the [MIT License](LICENSE). Keep the copyright and license notice with copies or substantial portions. Dependencies retain their own licenses. The Windows ZIP includes third-party notices. Provider tools and accounts are not bundled.

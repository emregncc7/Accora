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
| Claude | Claude Code CLI, `claude.exe` | Profiles, quota checks, review and optional manager |
| Gemini | Antigravity CLI, `agy.exe` | One shared local Google session, quota checks and review |
| DeepSeek | Windows `curl.exe` | Optional paid API, session-only key, balance and direct text questions |
| Git | `git.exe` | Optional for cloning |

Refresh quotas after sign-in. Automatic selection needs both recent quota measurements. A pinned role keeps its account. Fast mode may increase usage. Token counters cover managed calls with reported usage. They exclude independent terminals and external applications. A step can exceed the token budget before usage is reported.

### Quota status and DeepSeek

Green means measured within 15 minutes, yellow means outdated, red means a full quota or a failed check, and gray means missing data. The overview shows **used** percentages. Open a profile to see the remaining percentage too. The countdown runs locally. Other apps can spend quota between checks. Before a managed task, Accora checks stale profiles involved in that task. Automatic roles stop checking as soon as an eligible account is found.

For DeepSeek, save a profile and enter a [DeepSeek API key](https://platform.deepseek.com/) in its details. Connecting checks the balance. Disconnect or exit to forget the key. The free chat app does not cover [API charges](https://api-docs.deepseek.com/quick_start/pricing/). Select the profile directly, then approve each paid message. Only the current text is sent. No files, history, automatic roles or external CLI delegation. The default is `deepseek-flash`, with `deepseek-v4-pro` optional and a 1,024-token output cap. Live DeepSeek requests have not been tested with a funded account.

## Example review

> Check how the date parser handles leap days. Report missing tests without changing files.

Choose a worker in the project terminal. To delegate code selection, add a different Claude profile as the lightweight manager. In automatic scope the manager receives candidate paths and symbol names, then the worker receives selected snippets. Both calls consume tokens. For a known function, manual scope skips discovery.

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

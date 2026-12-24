<p align="center">
  <a href="README.md">English</a> &nbsp; · &nbsp; <a href="README.tr.md">Türkçe</a> &nbsp; · &nbsp; <strong>Deutsch</strong> &nbsp; · &nbsp; <a href="README.es.md">Español</a> &nbsp; · &nbsp; <a href="README.fr.md">Français</a>
</p>

![Accora](docs/accora.svg)

<h1 align="center">Accora</h1>
Halte deine beruflichen und privaten KI-Konten getrennt und nutze sie aus jeder KI-App auf deinem Windows-PC. Melde dich in Accora einmal bei Codex, Claude, Gemini oder einem lokalen LM-Studio-Modell an, sieh alle Nutzungslimits auf einem Bildschirm und sag dann in deiner gewohnten App „Lass das Accora machen“. Auch DeepSeek wird unterstützt.

## So funktioniert’s

1. Lege für jede KI, die du nutzt, ein Profil an und melde dich einmal an.
2. Klicke auf der Startseite einmal auf **Meinen Apps vorstellen**. Accora legt eine kurze Anleitung in den `skills`-Ordnern ab, die Claude Code, Codex, GitHub Copilot, OpenCode, Antigravity und Windsurf lesen, und aktiviert lokale Befehle.
3. Schreibe dort in einem neuen Chat „Lass das Accora machen“. Die App überträgt Änderungen mit `accora edit` und reine Leseanfragen mit `accora run`. Beim ersten Befehl in einem neuen Ordner wählst du in einem Fenster die Konten für dieses Projekt und ihre Rechte; die App sieht nur diese. Die App muss Befehle auf deinem PC ausführen können: In Claude Desktop geht das im Tab „Code“, nicht in „Chat“ und „Cowork“.

Eine Aufgabe läuft nur in dem Profil, das sie bekommen hat. Ist es beschäftigt oder sein Kontingent erschöpft, meldet Accora das und gibt die Arbeit nie an ein anderes Konto weiter. Dein Arbeitsprofil kannst du auf ein Arbeitsprojekt beschränken. Mehrere Profile können gleichzeitig an verschiedenen Dateien arbeiten.

## Ressourcenverbrauch

Im Leerlauf belegten sieben Prozesse einschließlich WebView2 rund 177 MB privaten Speicher, davon Accora selbst 5–9 MB. Ein separater CLI-Aufruf benötigte etwa 9 MB.

## Erste Schritte

1. Lade unter **Releases** die Dateien `accora-0.2.0-windows-x64.zip` und `SHA256SUMS.txt` herunter. Vergleiche den Hash mit einer vertrauenswürdigen Kopie der Prüfsummen.
2. Entpacke das Archiv und starte `accora.exe`. Du brauchst Windows x64 und Microsoft Edge WebView2. Die Anwendung ist nicht digital signiert.
3. Wähle unter **Ayarlar → Dil / Language** die Sprache **Deutsch** und klicke auf **Kaydet**. Einige Meldungen der Kommandozeile und der Anbieter bleiben in der Originalsprache.
4. Wähle **Profil hinzufügen** und gib dem Konto einen eindeutigen Namen. **Speichern und anmelden** öffnet die Anmeldung beim Anbieter.
5. Öffne unter **Projekte → +** einen vorhandenen Ordner, erstelle einen leeren Unterordner oder klone ein Git-Repository über HTTPS.

```powershell
Get-FileHash .\accora-0.2.0-windows-x64.zip -Algorithm SHA256
```

## Konten und Werkzeuge

Installiere die benötigten Programme, füge sie zum `PATH` hinzu und starte Accora neu.

| Anbieter | Lokales Werkzeug | Umfang |
| --- | --- | --- |
| Codex | `codex.exe` | Kontingente, Codeprüfung und ausdrücklich erlaubte Bearbeitung |
| Claude | `claude.exe` | Kontingente, Codeprüfung und ausdrücklich erlaubte Bearbeitung |
| Gemini | `agy.exe` | Eine gemeinsame lokale Google-Sitzung, Kontingente und Codeprüfung |
| LM Studio | `127.0.0.1:1234` | Lokaler Server mit geladenem Modell |
| DeepSeek | Windows `curl.exe` | Kostenpflichtige API, Guthaben und Änderungen an angegebenen Dateien |
| Git | `git.exe` | Optional zum Klonen |

Verbinde dein DeepSeek-Profil für diese Sitzung mit einem [API-Schlüssel](https://platform.deepseek.com/). Der kostenlose Chat deckt die [API-Kosten](https://api-docs.deepseek.com/quick_start/pricing/) nicht ab. Bei Änderungen wird der vollständige Inhalt der angegebenen Dateien übertragen.

Mit `--file` begrenzt du den Schreibzugriff auf bestimmte Dateien. Bei Änderungen mit LM Studio ist die Option erforderlich.

## Datenschutz

- Halte `%LOCALAPPDATA%\Accora` privat. Die Datenbank enthält unter anderem Projektpfade und Verbrauchswerte. Anbieter können Anmeldedaten und Verläufe speichern. Accora speichert keine Nachrichtentexte in SQLite.
- Accora sendet keine eigene Telemetrie. Bei Anmeldung, Kontingentabfragen, KI-Aufträgen und Git-Klonen können externe Dienste kontaktiert werden. Auch bei reinem Lesezugriff kann Code an einen Anbieter gehen.
- Lokale Befehle sind anfangs deaktiviert. Nach der Freigabe können andere Prozesse desselben Windows-Kontos Befehle in freigegebenen Ordnern ausführen.
- Prüfe den Desktop- und Schreibzugriff in den Projektberechtigungen. Auch das Profil braucht Schreibrechte. In den Einstellungen kannst du neuen Projekten und Profilen volle Rechte geben, einschließlich Befehlen und Paketinstallationen. Mit vollen Rechten haben die Befehlsfilter Grenzen, und Codex kann Projektdateien löschen.

## Selbst kompilieren

Voraussetzungen sind Rust Stable für Windows x64 MSVC, Microsoft C++ Build Tools, Windows SDK und WebView2. Das Skript arbeitet offline mit dem vorhandenen Cargo-Cache. Hinweise zum ersten Download stehen in der [englischen Anleitung](README.md#build-from-source).

```powershell
.\build.cmd test
.\build.cmd release
```

[MIT-Lizenz](LICENSE) · Das Windows-Paket enthält die Lizenzhinweise der Abhängigkeiten.

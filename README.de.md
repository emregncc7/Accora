<p align="center">
  <a href="README.md">English</a> &nbsp; · &nbsp; <a href="README.tr.md">Türkçe</a> &nbsp; · &nbsp; <strong>Deutsch</strong> &nbsp; · &nbsp; <a href="README.es.md">Español</a> &nbsp; · &nbsp; <a href="README.fr.md">Français</a>
</p>

![Accora](docs/accora.svg)

<h1 align="center">Accora</h1>
<p align="center"><strong>Für jedes Projekt das passende KI-Konto auswählen.</strong></p>

Accora verwaltet private Konten und Teamkonten auf einem Windows-PC. Du kannst ein Profil direkt auswählen, einem Projekt zuweisen oder anhand aktueller Kontingente automatisch auswählen lassen. In der Vorschau kannst du 12 Beispielprofile ohne Anmeldung ausprobieren.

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

| Anbieter | Lokales Werkzeug | Umfang |
| --- | --- | --- |
| Codex | `codex.exe` | Kontingente, Codeprüfung und ausdrücklich erlaubte Bearbeitung |
| Claude | `claude.exe` | Kontingente, Codeprüfung und optionale Aufgabenverteilung |
| Gemini | `agy.exe` | Eine gemeinsame lokale Google-Sitzung, Kontingente und Codeprüfung |
| DeepSeek | Windows `curl.exe` | Kostenpflichtige API, Guthaben und direkte Textfragen |

Unter **Profilrechte** kannst du Lesen, Bearbeiten, Erstellen und das separate Terminal einzeln freigeben. Aktiviere **Dateien schreiben** auch für das Projekt. Claude, Gemini und Codex schreiben nur bei **Auf Dateien anwenden**, `edit` oder `manage --edit`. Mit `--file` lässt sich das Schreiben auf einzelne Pfade beschränken.

Accora installiert keine Werkzeuge. Die automatische Auswahl erfordert aktuelle Werte für fünf Stunden und eine Woche. Bei einer festen Zuweisung wechselt Accora das Konto nicht. Der Fast-Modus kann den Verbrauch erhöhen.

Grün zeigt eine Messung der letzten 15 Minuten, Gelb eine alte Messung, Rot ein volles Kontingent oder einen Fehler und Grau fehlende Daten. Vor einer Aufgabe prüft Accora veraltete Werte der beteiligten Konten.

Speichere ein DeepSeek-Profil und verbinde in den Details einen API-Schlüssel für diese Sitzung. Der kostenlose Chat umfasst die [API-Kosten](https://api-docs.deepseek.com/quick_start/pricing/) nicht. Bestätige jede kostenpflichtige Nachricht. Übertragen wird nur der aktuelle Text ohne Dateien und Verlauf. Bisher nur offline getestet.

## Code prüfen

> Prüfe, wie die Datumsfunktion den 29. Februar verarbeitet. Nenne fehlende Tests, ohne Dateien zu ändern.

Wähle im Projektterminal ein Profil für die Prüfung. Ein optionaler Claude-Manager sieht die Namen möglicher Dateien und Symbole und wählt passende Codeabschnitte aus. Beide Profile verbrauchen Tokens. Wenn du die Funktion schon kennst, kannst du den Umfang manuell festlegen.

## Datenschutz

- Halte `%LOCALAPPDATA%\Accora` privat. Die Datenbank enthält unter anderem Projektpfade und Verbrauchswerte. Anbieter können Anmeldedaten und Verläufe speichern.
- Accora sendet keine eigene Telemetrie. Bei Anmeldung, Kontingentabfragen, KI-Aufträgen und Git-Klonen können externe Dienste kontaktiert werden. Auch bei reinem Lesezugriff kann Code an einen Anbieter gehen.
- Lokale Befehle sind anfangs deaktiviert. Nach der Freigabe können andere Prozesse desselben Windows-Kontos Befehle in freigegebenen Ordnern ausführen.

## Selbst kompilieren

Voraussetzungen sind Rust Stable für Windows x64 MSVC, Microsoft C++ Build Tools, Windows SDK und WebView2. Das Skript arbeitet offline mit dem vorhandenen Cargo-Cache. Hinweise zum ersten Download stehen in der [englischen Anleitung](README.md#build-from-source).

```powershell
.\build.cmd test
.\build.cmd release
```

[MIT-Lizenz](LICENSE) · Das Windows-Paket enthält die Lizenzhinweise der Abhängigkeiten.

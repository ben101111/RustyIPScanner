# Entwicklung

[English](../development.md) · **Deutsch** · [Projektübersicht](README.md)

> [!WARNING]
> Die [Defender-Meldungen](security.md) zu 0.4.0 und 0.5.0-rc.2 sind ungeklärt. Die Auslieferung der Windows-EXE und der Starttest der Oberfläche sind ausgesetzt. Die Anwendung nicht starten und keine Schutzmaßnahmen umgehen. Betroffene Dateien in Quarantäne belassen.

Die folgenden Pfade und Befehle dokumentieren den Build und die Prüfungen im Stammverzeichnis des Projekts.

- Der Referenzbuild entstand mit Rust 1.100.1, Cargo, dem Ziel x86_64-pc-windows-gnu und MinGW-w64. Die Release-Einstellungen stehen in [Cargo.toml](../../Cargo.toml). [Cargo.lock](../../Cargo.lock) fixiert die Versionen der Rust-Abhängigkeiten.
- Unter Linux werden der Rust-Zielstandard, x86_64-w64-mingw32-gcc und x86_64-w64-mingw32-windres benötigt. Für den Referenzbuild nach dem Abrufen der Abhängigkeiten `bash scripts/build-gnu.sh` ausführen. Die Pfade zum lokalen Cargo-Cache werden im Build auf `/cargo` vereinheitlicht. MinGW-w64 wurde mit GCC 14 (POSIX) und Binutils 2.44 verwendet. Die Datei entsteht unter `target/x86_64-pc-windows-gnu/release/rustyipscanner.exe`.
- Für einen eigenen MSVC-Build mit installiertem Windows SDK ist in einer x64 Native Tools-Konsole mit rc.exe und Rust das Kommando `cargo build --locked --release --target x86_64-pc-windows-msvc` vorgesehen. Dieser alternative Build wurde hier nicht ausgeführt.
- `cargo test --locked` führt die Tests mit simulierten Netzwerkdaten aus. Für eine SVG-Vorschau kann die Umgebungsvariable RUSTYIPSCANNER_PREVIEW auf ein vorhandenes Verzeichnis zeigen. Die erzeugten Vorschauen verwenden ausschließlich Beispieldaten.
- src/model.rs enthält Adressgrenzen, Ergebnisvergleich, Sortierung und CSV. src/engine.rs koordiniert die Abfragen. src/net.rs bindet die Windows-Netzwerkfunktionen an. src/app.rs verwaltet den Anwendungszustand. src/dashboard.rs, src/ui.rs, src/paint.rs und src/windows.rs bilden die Oberfläche.
- src/registry.rs liest die mitgelieferte Datei assets/oui.bin genau einmal und sucht Präfixe in sortierten Tabellen. Die Namensliste wird im Arbeitsspeicher gemeinsam genutzt. Für einen Build der mitgelieferten Version sind weder Python noch die Originaldateien der IEEE erforderlich.
- Hinweise zu Rust, windows-sys, windows-link, miniz_oxide und adler2 befinden sich in [licenses](../../licenses/). Die ausführbare Datei enthält zusätzliche Hinweise als Ressource.

## Zweisprachige Oberfläche

Die Voreinstellung richtet sich nach der Windows-Anzeigesprache. Bei deutscher Anzeigesprache startet RustyIPScanner auf Deutsch, sonst auf Englisch. Die manuelle Wahl in **Sprache / Language** schreibt nur `de` oder `en` in `%LOCALAPPDATA%\RustyIPScanner\language.txt`. Der Wechsel zur Automatik entfernt die Datei.

Die Datei `src/i18n.rs` behandelt Sprachauswahl und Speicherung. Statische Texte verwenden `tr` und formatierte Texte `tf!`. Die Meldungen der Hintergrundaufgaben sind in `src/i18n/messages.rs` nach Schlüssel zusammengefasst. Sie werden bei der Anzeige übersetzt, damit der Sprachwechsel auch bereits eingetroffene Meldungen aktualisiert.

Bei Änderungen an sichtbaren Texten beide Sprachen prüfen. Dazu gehören die Hauptansicht, die Portübersicht, Kontextmenüs, Hinweise, Fehlermeldungen, kopierte Zeilen und die CSV-Überschriften. Das CSV-Trennzeichen bleibt in beiden Sprachen ein Semikolon. Die [deutsche](preview.png) und die [englische Vorschau](../preview.png) basieren auf simulierten Daten. Für den nativen Windows-Test gilt die [Freigabecheckliste](release.md).

## Projektwebsite auf GitHub Pages

Öffne [docs/index.html](../index.html) für die lokale Vorschau direkt im Browser. Die Seite startet auf Englisch und lässt sich auf Deutsch umschalten. Die statische Website benötigt weder einen Build noch externe Skripte. Belasse `docs/.nojekyll` neben der HTML-Datei.

Während der [Microsoft-Prüfung](security.md) zeigt der Statuslink die Dateidaten an. Der öffentliche Download bleibt deaktiviert. Die HTML-Felder für Tag und Prüfsumme bleiben leer. Eine lokale Änderung der Konfiguration oder ein neues Release auf GitHub kann eine offene Meldung zu einer Prüfsumme nicht aufheben. Das Repository verwaltet den Prüfstatus. Es gibt keine automatische Verbindung zum Microsoft-Vorgang.

Die Windows-Schaltfläche unterstützt freigegebene stabile Versionen und ausdrücklich geprüfte Vorabversionen. Sie gleicht Repository, Tag, Veröffentlichungsstatus, Release-Typ, Dateinamen, positive Dateigröße und SHA-256 mit den [öffentlichen Release-Daten](https://docs.github.com/en/rest/releases/releases#get-a-release-by-tag-name) ab. Ein Tag wie `vX.Y.Z-rc.N` erfordert ein GitHub-Prerelease und die vollständige Version im Dateinamen. Ein Tag wie `vX.Y.Z` erfordert ein stabiles Release. Schlägt die Prüfung fehl, bleibt der Download deaktiviert. Die Website wechselt nie automatisch zum neuesten Release.

Mit `node --test tests/windows-download.test.js` lässt sich die Schaltfläche anhand simulierter Release-Metadaten prüfen.

Ein separater Textlink führt zum Quellcode-ZIP für den Commit `de526eb55c54bdc4ee2160636d435963df006a2e`. Bei der Prüfung dieses Stands wurden keine ausführbaren Programmdateien gefunden. Archive und ausführbare Dateien dürfen nicht in `docs/` liegen. `docs/downloads/` niemals veröffentlichen.

Führe vor dem Push auf `main` den Befehl `python3 tests/verify_pages.py` aus. Auch GitHub Actions prüft damit den Ordner `docs/` auf Archive und ausführbare Dateien. GitHub Pages veröffentlicht unabhängig von der CI direkt aus dem Branch. Eine fehlgeschlagene Prüfung verhindert die Veröffentlichung daher nicht.

Sobald die Dateien auf GitHub liegen, öffne im Repository **Settings → Pages**. Wähle unter **Source** die Option **Deploy from a branch**. Stelle `main` und `/docs` ein und klicke auf **Save**. Weitere Informationen bietet die [GitHub-Anleitung](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site).

Bei einer üblichen Projektadresse wie `https://owner.github.io/repository/` erstellt die Seite die Repository-Links aus der URL. Du musst keinen Benutzernamen eintragen. Bei einer eigenen Domain setze in `docs/index.html` den Eintrag `<meta name="github-repository" content="owner/repository">` und ersetze `owner/repository` durch den GitHub-Konto- oder Organisationsnamen und den Namen des Repositorys.

## Lokale Prüfungen

In der Projektwurzel mit Rust 1.100.1, Cargo, Clippy, rustfmt und Python 3.11 oder neuer ausführen. Für erneute Offline-Builds müssen die Abhängigkeiten bereits lokal vorliegen.

~~~sh
cargo fetch --locked
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
python3 tests/verify_pages.py
python tests/verify_snapshot.py
~~~

Das Python-Skript kontrolliert den SHA-256-Wert der mitgelieferten Datenbank, liest die Einträge unabhängig von Rust und startet alle Rust-Tests. Der Abgleich mit den ursprünglichen CSV-Dateien ist ein separater Testweg. Alle Tests der Netzfunktionen verwenden lokale Testdaten. Die PowerShell-Prüfung verwendet simulierte Windows-Antworten.

~~~powershell
.\tests\Test-WindowsInventory.ps1
~~~

## Windows-Build

Der Windows-Job verwendet die x64-Entwicklerkonsole mit Windows SDK, `rc.exe` im Suchpfad und Rust für MSVC. Die folgenden Schritte testen und kompilieren den Code, ohne die Oberfläche zu öffnen.

~~~powershell
cargo test --locked
cargo build --locked --release
~~~

Der [mitgelieferte Workflow](../../.github/workflows/check.yml) setzt die Windows- und Linux-Prüfungen getrennt um. Der automatische Starttest der Oberfläche ist ausgesetzt. Die übrigen Prüfungen bleiben aktiv. Der Workflow veröffentlicht keine Binärdateien. Ein MSVC-Build hat andere Bytes als ein GNU-Build. Für einen Vergleich die gleiche Toolchain, dieselben Zielbibliotheken, dieselben Abhängigkeiten und dieselbe Buildkonfiguration verwenden.

## Verzeichnisstand aktualisieren und prüfen

Die vier öffentlichen CSV-Dateien heißen [oui.csv](https://standards-oui.ieee.org/oui/oui.csv), [mam.csv](https://standards-oui.ieee.org/oui28/mam.csv), [oui36.csv](https://standards-oui.ieee.org/oui36/oui36.csv) und [iab.csv](https://standards-oui.ieee.org/iab/iab.csv). Die Datei [assets/ieee.txt](../../assets/ieee.txt) dokumentiert den Datenstand mit den jeweiligen Prüfsummen. Das Verzeichnis mit den Originaldateien wird in den folgenden Befehlen als `ieee` bezeichnet.

1. Zum Erzeugen einer neuen Datenbank `python assets/oui.py ieee 2026-12-21` im Projektordner ausführen und das Datum an den neuen Stand anpassen. Nur Präfixe und Organisationsnamen werden übernommen. Adressangaben der Organisationen bleiben außen vor.
2. Mit `python tests/verify_ieee.py ieee` die Tests einschließlich des Abgleichs mit den Originaldateien ausführen. Dafür werden die heruntergeladenen CSV-Dateien des dokumentierten Stands sowie die lokal vorhandenen Cargo-Abhängigkeiten benötigt. Der Abgleich vergleicht jeden Eintrag und für jeden Block beide Grenzadressen mit den von Rust ermittelten Werten. Bei geänderten Zuteilungen die betroffenen Testfälle prüfen.
3. Den Datenstand in Dokumentation und Ressourcen anpassen und die EXE neu bauen. Der reguläre Befehl `cargo test --locked` lässt ausschließlich den separaten Abgleich mit den nicht im Archiv enthaltenen Original-CSV-Dateien aus.

Die Profil- und Ergebnislogik liegt in src/services.rs und src/jobs.rs. src/connection.rs implementiert die Windows-Verbindungsprüfung und die lokalen Porttabellen. src/inventory.ps1 ist als fester Text in der EXE eingebettet und wird ausschließlich für die manuelle Abfrage eines anderen Windows-Rechners verwendet. tests/Test-WindowsInventory.ps1 prüft die Syntax und die Filterung mit simulierten DNS- und CIM-Antworten.

Als Referenz dienen die Microsoft-Dokumentationen zu [GetExtendedTcpTable](https://learn.microsoft.com/windows/win32/api/iphlpapi/nf-iphlpapi-getextendedtcptable), [GetExtendedUdpTable](https://learn.microsoft.com/windows/win32/api/iphlpapi/nf-iphlpapi-getextendedudptable), [New-CimSession](https://learn.microsoft.com/powershell/module/cimcmdlets/new-cimsession) und [ShellExecuteW](https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shellexecutew).

# Checkliste für eine Veröffentlichung

[English](../release.md) · **Deutsch** · [Projektübersicht](README.md)

> [!WARNING]
> **Die Auslieferung der Windows-EXE ist ausgesetzt.** Die [Defender-Meldungen](security.md) zu 0.4.0 und 0.5.0-rc.2 sind ungeklärt. Betroffene Dateien in Quarantäne belassen. Solange die Meldung zum betreffenden Build offen ist, die Anwendung nicht starten, keine Ausnahme einrichten und keine Windows-EXE weitergeben.

## Quellcode und Workflow

- [ ] Projektlizenz festlegen. Hinweise zu Drittsoftware und IEEE-Registerdaten einschließlich der Bedingungen für die Weitergabe prüfen. Eine öffentliche Projektseite allein vergibt keine Open-Source-Lizenz.
- [ ] Den Inhalt des Projektordners in das Repository übernehmen, einschließlich der versteckten Dateien und des Ordners **.github**. Vor dem ersten Push auf Kundendaten, Zugangsdaten, private Schlüssel und lokale Build-Artefakte prüfen.
- [ ] Private Sicherheitsmeldungen im Repository aktivieren oder einen vertraulichen Meldeweg angeben.
- [ ] Prüfen, dass die Status-Schaltfläche die Prüfdaten öffnet und der Download deaktiviert ist. Die Felder `windows-release-tag` und `windows-sha256` in `docs/index.html` müssen während des Auslieferungsstopps leer bleiben.
- [ ] Prüfen, dass ein separater Textlink zum Quellcode-ZIP für den Commit `de526eb55c54bdc4ee2160636d435963df006a2e` führt. Bei der Prüfung dieses Stands wurden keine ausführbaren Programmdateien gefunden.
- [ ] Vor dem Push `python3 tests/verify_pages.py` ausführen. Archive und ausführbare Dateien aus `docs/` fernhalten. `docs/downloads/` niemals veröffentlichen. GitHub Pages veröffentlicht `main` → `/docs` unabhängig von der CI.
- [ ] Die beiden Jobs in [Build and verify](../../.github/workflows/check.yml) auf dem vorgesehenen Commit erfolgreich ausführen. Die Prüfungen veröffentlichen keine Dateien. Der automatische Starttest der Windows-Oberfläche ist ausgesetzt. Die übrigen Prüfungen bleiben aktiv.

## Voraussetzungen für die Wiederaufnahme der Windows-Tests

- [ ] Die Herstellerbewertung zur genauen EXE dokumentieren. Die frühere Meldung getrennt verfolgen. Eine erfolgreiche CI-Prüfung klärt keinen Defender-Fund.
- [ ] Den vorgesehenen Build in einer isolierten Windows-x64-Testumgebung mit aktuellen Schutzinformationen prüfen. Datum, SHA-256 und Signaturversion dokumentieren. Bei Erkennung abbrechen und mit dem Hersteller klären. Die Anwendung nicht als Ausnahme zulassen.

## Funktionsprüfung nach Freigabe

- [ ] Start und reguläres Beenden als Standardbenutzer testen. Ohne gewählten Adapter muss das Fenster bedienbar bleiben.
- [ ] Darstellung unter Windows 10 und 11 bei 100, 125 und 150 Prozent Skalierung prüfen. Zwischen Monitoren wechseln. Suchfeld, Schaltflächen, Detailansicht und Zeilenauswahl testen.
- [ ] In einem freigegebenen Testnetz bekannte Ergebnisse mit der Inventarliste vergleichen. Cache, lokales Gerät, nicht antwortende Geräte und zufällige MAC-Adressen unterscheiden.
- [ ] Suchfilter während eines Laufs ändern, mehrfach abbrechen und den Adapter wechseln. Keine alten Namen oder Browseraktionen dürfen auf ein neues Ziel übergehen.
- [ ] Browseröffnung nur nach bewusster Auswahl prüfen. Standardbrowser und Zertifikatsprüfung unverändert lassen.
- [ ] Windows-Portliste lokal testen. Eine Fernabfrage zunächst ablehnen. Bei Bedarf ausschließlich mit freigegebenem Testrechner und Leserechten prüfen. Keine Sicherheitsrichtlinien für den Test herabsetzen.
- [ ] CSV-Export mit Umlauten, gesperrtem Ziel und vorhandener Datei prüfen. Zwischenablage und Export auf sichere Darstellung von formelähnlichen Namen prüfen.

### Sprache und Exporte

- [ ] In einem frischen Testprofil die Automatik prüfen. Bei deutscher Windows-Anzeigesprache muss die Oberfläche deutsch erscheinen. Bei englischer und einer weiteren Anzeigesprache muss sie englisch erscheinen.
- [ ] Die Sprachauswahl über **DE** oder **EN** in der Statusleiste, **Sprache / Language** in den Optionen sowie **Strg+Umschalt+L** aufrufen. **Strg+L** muss weiterhin die Adapterwahl öffnen.
- [ ] Beide manuellen Einstellungen nacheinander auswählen und die Anwendung jeweils neu starten. In `%LOCALAPPDATA%\RustyIPScanner\language.txt` darf nur `de` oder `en` stehen. Nach der Rückkehr zur Automatik muss die Datei entfernt sein und die Windows-Anzeigesprache wieder gelten.
- [ ] Bei einer nicht beschreibbaren Spracheinstellung muss die Anwendung weiterhin bedienbar bleiben. Die Änderung gilt dann nur für die laufende Sitzung.
- [ ] In beiden Sprachen die minimale Fenstergröße und die Skalierungsstufen prüfen. Auf lesbare Schaltflächen, Menüs, Hilfe, Statusmeldungen, Bestätigungen und Fehlertexte achten. Eine offene Auswahl darf beim Sprachwechsel keine Geräteaktion auslösen.
- [ ] Dieselben Testdaten in beiden Sprachen exportieren. Die Liste, die Portübersicht und die kopierte Zeile auf passende Beschriftungen prüfen. Adressen und Portnummern müssen übereinstimmen. Jede CSV muss UTF-8 mit BOM und das Semikolon als Trennzeichen verwenden.
- [ ] Die [englische Projektseite](../../README.md) und die [deutsche Übersetzung](README.md) auf wechselseitige Links und passende Beispielbilder prüfen.

## Künftige Release-Dateien nach Freigabe

- [ ] Das künftige öffentliche Windows-x64-Release auf GitHub unabhängig prüfen und ausdrücklich freigeben lassen. Die Schaltfläche darf nur direkt zur `.exe` des geprüften Releases führen. Release Candidates als Vorabversionen kennzeichnen. Ein erfolgreicher Metadatenabgleich erteilt keine automatische Freigabe.
- [ ] Mit `node --test tests/windows-download.test.js` und simulierten Metadaten prüfen, dass die Schaltfläche bei Entwürfen und abweichenden Release-Typen deaktiviert bleibt. Dasselbe gilt, wenn Repository, Tag, Dateiname oder SHA-256 fehlen oder abweichen. Siehe [Freigabekriterien](development.md#projektwebsite-auf-github-pages).
- [ ] Falls ein eigenes Code-Signing-Zertifikat vorhanden ist, die endgültige Binärdatei signieren und die Signatur verifizieren. Private Schlüssel gehören weder ins Repository noch in das ZIP.
- [ ] Nach jeder Änderung einschließlich Signatur die Prüfsumme über die tatsächliche Release-Datei neu erzeugen. Einen frisch heruntergeladenen Build anhand der veröffentlichten Prüfsumme kontrollieren.
- [ ] Defender-Prüfung der endgültigen Datei dokumentieren und alle Warnungen klären. Tag, Version, Prüfstatus und tatsächlich getestete Windows-Versionen festhalten. Bei offenen Tests die Kennzeichnung als Vorabversion beibehalten.

[GitHub-Lizenzierung](https://docs.github.com/de/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository) · [Microsoft-Dateianalyse](https://www.microsoft.com/en-us/wdsi/filesubmission) · [Microsoft SignTool](https://learn.microsoft.com/de-de/windows/win32/seccrypto/signtool)

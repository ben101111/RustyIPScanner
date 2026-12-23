# Sicherheitsinformationen

[English](../../SECURITY.md) · **Deutsch** · [Projektübersicht](README.md)

## Defender-Prüfung

**23. Dezember 2026 · Die Microsoft-Analyse läuft.** Der öffentliche Windows-Download pausiert. Nach einer Aktualisierung der lokalen Schutzinformationen trat die Warnung auf einem Rechner laut Rückmeldung nicht mehr auf. Die ursprüngliche Meldung bleibt ungeklärt. Eine abschließende Bewertung liegt noch nicht vor.

| Referenz | Wert |
| --- | --- |
| Datei | `RustyIPScanner-0.5.0-rc.2-x64.exe` |
| Größe | 1.050.624 Bytes |
| Signatur | Keine eingebettete Authenticode-Signatur |
| SHA-256 | `0b193a1f13bf3f2249d6e9e02d3fe10aa03d9c973e826c0fcbf29457c9da60b5` |
| Quellstand der Anwendung | `de526eb55c54bdc4ee2160636d435963df006a2e` |
| Gemeldeter Fund | `Trojan:Win32/Wacatac.C!ml` |

Defender meldete die EXE im damaligen Download-ZIP. Die Datei wurde laut Rückmeldung nur heruntergeladen. Für die damalige Kopie auf dem betroffenen Computer liegt keine unabhängig erhobene Prüfsumme vor. Ein erneuter Build aus den zugehörigen Quellen mit derselben Linux-Werkzeugkette war bytegleich mit der archivierten Windows-EXE. Der Vergleich identifiziert den Build. Er belegt keine Unbedenklichkeit.

Die frühere Meldung zu **0.4.0** betrifft eine andere Datei. Die Website bietet keine ältere Version als Ersatz an.

## Verhalten bei einer Warnung

Bei einer Warnung die Datei nicht starten, keine Ausnahme einrichten und eine gesperrte Datei in Quarantäne belassen. Eine bereits zugelassene Bedrohung in Windows-Sicherheit unter **Viren- & Bedrohungsschutz → Zugelassene Bedrohungen** wieder auf **Nicht zulassen** setzen. Schutzinformationen aktualisieren und eine vollständige Überprüfung durchführen. Auf verwalteten Geräten die zuständige IT-Sicherheit einbeziehen.

Für eine Meldung genügen Produktversion, Betriebssystem, Erkennungsname, Schutzsignaturversion, Zeitpunkt und SHA-256, soweit ohne Wiederherstellung verfügbar. Die [Microsoft-Analyse](https://www.microsoft.com/en-us/wdsi/filesubmission) kann die betroffene Datei prüfen. Nur zur Weitergabe freigegebene Dateien übermitteln. Eine Prüfsumme allein belegt keine Unbedenklichkeit.

## Rückmeldung von Microsoft

Den laufenden Vorgang im [Microsoft-Portal](https://www.microsoft.com/en-us/wdsi/filesubmission) prüfen. Die Bewertung mit dem SHA-256-Wert der **EXE** vergleichen. Für die ZIP-Datei gilt ein anderer Wert. Die Rückmeldung vertraulich aufbewahren und das Ergebnis für den genauen Build vor der Entscheidung über eine Veröffentlichung dokumentieren. Persönliche Angaben und Zugangsdaten gehören nicht ins Repository.

## Verhalten der Anwendung

- Beim Start werden lokale Adapter und die Windows-Nachbartabelle gelesen. Die aktive Gerätesuche erfordert eine Benutzeraktion.
- Die Suche arbeitet im direkt angeschlossenen privaten IPv4-Bereich. Die optionale Namensauflösung kann den konfigurierten DNS-Server kontaktieren.
- Die TCP-Profile enthalten feste Ports. Sie verwenden keine Anmeldedaten. Eine bestätigte TCP-Verbindung lässt keine Aussage über Zertifikate oder die Sicherheit eines Dienstes zu.
- Webaktionen übergeben dem Standardbrowser eine HTTP- oder HTTPS-Adresse mit numerischer IPv4-Adresse. Weiterleitungen und Zertifikatsprüfung liegen beim Browser. Bei unbekannten Geräten keine vertraulichen Zugangsdaten eingeben.
- Eine manuelle Windows-Fernabfrage erfordert eine ausdrückliche Bestätigung. Sie startet das mitgelieferte [PowerShell-Skript](../../src/inventory.ps1) lokal unter dem angemeldeten Konto. Die Zieladresse stammt aus der Geräteliste. Das Skript nutzt Kerberos und fordert keine Kennwörter an. Es ändert keine Berechtigungen, WinRM-Einstellungen oder Firewallregeln.
- Die manuelle Sprachwahl speichert nur `de` oder `en` in `%LOCALAPPDATA%\RustyIPScanner\language.txt`. Die Option **Automatisch (Windows)** entfernt die Datei.
- Die Anwendung ändert keine Defender-Einstellungen. Sie speichert keine Scan-Historie auf der Festplatte. Exportdateien und die Windows-Zwischenablage können vertrauliche Gerätedaten enthalten.

## Vertrauliche Hinweise

Bitte keine Kundendaten, internen Hostnamen, Zugangsdaten, ungekürzten Ereignisprotokolle oder verdächtigen Dateien in öffentlichen Issues hinterlegen. Für vertrauliche Meldungen die private Schwachstellenmeldung des Repositorys verwenden, sofern aktiviert. Andernfalls zunächst ohne technische Details einen privaten Kontaktweg beim Betreiber anfragen.

[Microsoft-Hilfe zu Windows-Sicherheit](https://support.microsoft.com/de-de/windows/security/threat-malware-protection/virus-and-threat-protection-in-the-windows-security-app)

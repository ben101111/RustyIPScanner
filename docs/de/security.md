# Sicherheitsinformationen

[English](../../SECURITY.md) · **Deutsch** · [Projektübersicht](README.md)

## Erkennungen abklären

Für Version 0.4.0 liegt eine Meldung zu Microsoft Defender vor. Der SHA-256-Wert der gemeldeten Datei stimmt mit dem damaligen Paket und einem erneuten Build überein. Das bestätigt die Zuordnung zum Build. Die Ursache bleibt offen. Der aktuelle Release-Kandidat ist separat zu prüfen.

Bei einer Warnung die Datei nicht starten, keine Ausnahme einrichten und eine gesperrte Datei in Quarantäne belassen. Eine bereits zugelassene Bedrohung in Windows-Sicherheit unter **Viren- & Bedrohungsschutz → Zugelassene Bedrohungen** wieder auf **Nicht zulassen** setzen. Schutzinformationen aktualisieren und eine vollständige Überprüfung durchführen. Auf verwalteten Geräten die zuständige IT-Sicherheit einbeziehen.

Für eine Meldung genügen Produktversion, Betriebssystem, Erkennungsname, Schutzsignaturversion, Zeitpunkt und SHA-256, soweit ohne Wiederherstellung verfügbar. Die [Microsoft-Analyse](https://www.microsoft.com/en-us/wdsi/filesubmission) kann die betroffene Datei prüfen. Nur zur Weitergabe freigegebene Dateien übermitteln. Eine Prüfsumme allein belegt keine Unbedenklichkeit.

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

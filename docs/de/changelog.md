# Änderungen

[English](../../CHANGELOG.md) · **Deutsch** · [Projektübersicht](README.md)

## Website und Prüfstatus · 23. Dezember 2026

- Die zweisprachige Website zeigt den Status der [Microsoft-Prüfung](security.md) und die Dateidaten mit kopierbarer Prüfsumme. Während der Prüfung führt der Status-Button zu diesen Angaben.
- Der direkte Windows-Link gleicht Version, Release-Typ, Repository, Dateinamen und SHA-256 eines freigegebenen Releases mit GitHub ab. Das Quellarchiv hat einen separaten Link.
- Die neuen Tests decken unter anderem laufende Prüfungen, Entwürfe, abweichende Prüfsummen, doppelte Dateien und Vorabversionen ab. Anwendung und Build-Einstellungen sind unverändert.

## 0.5.0-rc.2 · 23. Dezember 2026

- Die Oberfläche ist auf Deutsch und Englisch verfügbar. Beim ersten Start folgt sie der Windows-Anzeigesprache. Für andere Anzeigesprachen verwendet sie Englisch.
- Die Sprachauswahl öffnet sich über **DE** oder **EN** in der Statusleiste, über **Sprache / Language** in den Optionen oder mit **Strg+Umschalt+L**.
- Die manuelle Wahl speichert `de` oder `en` in `%LOCALAPPDATA%\RustyIPScanner\language.txt`. Die automatische Auswahl entfernt die Datei.
- Die Beschriftungen im CSV-Export und in kopierten Zeilen folgen der gewählten Sprache. Das CSV-Trennzeichen bleibt das Semikolon.
- Die [englische Projektseite](../../README.md) und die [deutsche Übersetzung](README.md) zeigen jeweils eine Vorschau mit Beispieldaten.

## 0.5.0-rc.1 · 23. Dezember 2026

- Der neue Produktname RustyIPScanner erscheint in Fenster, Dateieigenschaften, Hilfetexten und Exporten.
- Nach dem Stoppen verändern verspätete Antworten die angezeigte Liste nicht mehr. Ein unterbrochener Lauf ersetzt keinen vollständigen Vergleichsstand.
- Ändert sich das Netzwerk, verwirft die Anwendung ungültige Portresultate. Neue Namen werden bei einem erkannten MAC-Wechsel nicht dem vorherigen Gerät zugeordnet.
- Ein Wechsel der Auswahl oder des Filters verwirft ausstehende Browseraktionen. Gedrückthalten der Eingabetaste öffnet keine weiteren Browserfenster.
- Die Detailansicht unterscheidet ungeprüfte, abgebrochene und unklare Ergebnisse. Eine nachträgliche Webprüfung bleibt im Datenbankprofil erkennbar.
- Die Windows-Fernabfrage fragt vor dem Start nach. Mehrdeutige DNS-Antworten einschließlich zusätzlicher IPv6-Adressen werden abgelehnt. Windows begrenzt die Laufzeit des Hilfsprozesses auf die Lebensdauer der Anwendung.
- CSV-Dateien werden erst nach erfolgreichem Schreiben ersetzt. Die Zwischenablage behandelt formelähnliche Namen wie der CSV-Export.
- Der Quellcode enthält Windows- und Linux-Prüfungen für GitHub Actions. Automatische Veröffentlichungen sind deaktiviert.

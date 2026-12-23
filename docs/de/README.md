# RustyIPScanner

**Windows x64 · Rust · Portabel · 0.5.0-rc.2**

[English](../../README.md) · **Deutsch**

RustyIPScanner zeigt Geräte im direkt angeschlossenen privaten IPv4-Netz. Die Liste unterscheidet aktuelle Antworten von älteren Einträgen im Windows-Cache. Auf der Netzkarte siehst du die Adressbelegung. In der Seitenleiste findest du den registrierten Inhaber des MAC-Präfixes und die Ergebnisse des gewählten TCP-Profils.

> **Status der Vorabversion**
>
> Für Version 0.4.0 wurde eine Defender-Erkennung gemeldet. Die Bewertung ist offen. Dieser Build ist unsigniert. Die nativen Windows-Tests und die Defender-Prüfung dieser EXE stehen noch aus. Bei einer Warnung die Datei in Quarantäne belassen, nicht starten und keine Ausnahme einrichten. Beachte die [Sicherheitshinweise](security.md) und die [Freigabecheckliste](release.md).

![RustyIPScanner mit ausgewähltem NAS und eingeblendeter Netzkarte](preview.png)

*Gerenderte Vorschau mit Beispieldaten. Die Windows-Schrift kann leicht abweichen.*

## Sprache wählen

Die Sprachauswahl öffnest du mit **Strg+Umschalt+L**, über die Schaltfläche **DE** oder **EN** unten in der Statusleiste oder in den Optionen unter **Sprache / Language** beziehungsweise **Language / Sprache**.

- **Automatisch (Windows)** verwendet Deutsch bei deutscher Windows-Anzeigesprache und sonst Englisch. Das ist die Voreinstellung.
- **Deutsch** und **English** gelten auch beim nächsten Start. RustyIPScanner speichert dafür nur `de` oder `en` in `%LOCALAPPDATA%\RustyIPScanner\language.txt`. Die automatische Auswahl entfernt diese Datei. Schlägt das Speichern fehl, gilt die Änderung nur für die aktuelle Sitzung.

CSV-Überschriften und Beschriftungen in kopierten Zeilen folgen der gewählten Sprache. Die CSV-Dateien verwenden in beiden Sprachen UTF-8 mit BOM und ein Semikolon als Trennzeichen.

## Schnellstart

1. In einem isolierten eigenen oder ausdrücklich freigegebenen Testnetz den Adapter wählen. Beim Start liest RustyIPScanner die lokalen Adapter und die Windows-Nachbartabelle ein.
2. Unter **Ports** das Profil auswählen. **Web** ist voreingestellt. **Aus** deaktiviert die automatischen TCP-Prüfungen.
3. **F5** startet die Suche. **Esc** stoppt sie. Die Spalten lassen sich sortieren. **Strg+F** sucht beispielsweise nach einem Gerätenamen, einer MAC-Adresse oder einem erreichbaren Port wie `port:443`.
4. Eine Zeile auswählen und per Doppelklick die verfügbare Weboberfläche im Standardbrowser öffnen. HTTPS hat Vorrang. Fehlt die Webprüfung, werden zunächst die TCP-Ports 443 und 80 dieses Geräts geprüft. Weiterleitungen und Zertifikatsprüfung übernimmt der Browser.
5. Mit **Strg+E** die gefilterte Liste in der aktuellen Reihenfolge exportieren. In der Portübersicht wird die Ergebnistabelle des ausgewählten Geräts exportiert. Behandle Exporte und Inhalte der Zwischenablage vertraulich.

## Funktionsumfang und Grenzen

- Der Suchbereich umfasst höchstens den lokalen /24-Abschnitt eines direkt verbundenen privaten IPv4-Netzes. Eine ausbleibende Antwort belegt keine freie IP-Adresse.
- Die vier Profile **Web**, **Standard**, **Datenbanken** und **Standard + DB** prüfen feste TCP-Ports. Ein erfolgreicher Verbindungsaufbau identifiziert den Dienst nicht zweifelsfrei.
- 59.438 MAC-Präfixe sind in der EXE enthalten. Die Zuordnung erfolgt lokal und kann sich auf den Netzwerkadapter beziehen. Lokal vergebene Adressen erhalten keine Herstellerangabe. Die optionale Namensauflösung kann die konfigurierten DNS-Server kontaktieren.
- Die Windows-Portliste nutzt auf dem eigenen Gerät die lokalen Betriebssystemtabellen. Eine Fernabfrage erfordert eine Bestätigung, Berechtigungen und eindeutiges DNS. Für diesen Schritt werden Windows PowerShell, WinRM und Kerberos verwendet. Eine Firewall kann den Zugriff auf einen lokal gebundenen Port blockieren.
- RustyIPScanner benötigt keine Installation und fordert keine Rechteerhöhung an. Die Anwendung enthält keinen automatischen Upload und keinen Update-Dienst. Nur ein manueller CSV-Export schreibt Scanergebnisse auf die Festplatte.

## GitHub Pages

Du kannst die [zweisprachige Website](../index.html) direkt im Browser öffnen. Die [Anleitung für GitHub Pages](development.md#projektwebsite-auf-github-pages) erklärt die Veröffentlichung aus dem Ordner `/docs` auf `main`.

## Dokumentation

[Bedienung und Tastatur](usage.md) · [Entwicklung und Tests](development.md) · [Änderungen](changelog.md) · [Sicherheit](security.md) · [Freigabe](release.md)

Hinweise zu eingebundenen Komponenten stehen unter [licenses](../../licenses/) und [assets/dependencies.txt](../../assets/dependencies.txt). Der [Datenstand](../../assets/ieee.txt) enthält Quellen und Prüfsummen. Eine Lizenz für den eigenen Projektcode ist noch nicht festgelegt.

# RustyIPScanner verwenden

[English](../usage.md) · **Deutsch** · [Projektübersicht](README.md)

> [!WARNING]
> Der Windows-Download ist ausgesetzt. Starte die gemeldeten Dateien nicht und belasse sie in Quarantäne. Beachte die [Angaben zur Defender-Prüfung](security.md), bevor du diese Anleitung verwendest.

## Sprache wechseln

Öffne die Sprachauswahl über die Schaltfläche **DE** oder **EN** unten in der Statusleiste. Alternativ drückst du **Strg+Umschalt+L** oder wählst im Optionsmenü **Sprache / Language** beziehungsweise **Language / Sprache**.

| Auswahl | Verhalten |
| --- | --- |
| Automatisch (Windows) | Voreinstellung. Bei deutscher Windows-Anzeigesprache erscheint die Oberfläche auf Deutsch, sonst auf Englisch. |
| Deutsch | Die Oberfläche bleibt auch nach einem Neustart auf Deutsch. |
| English | Die Oberfläche bleibt auch nach einem Neustart auf Englisch. |

Bei manueller Wahl legt RustyIPScanner im jeweiligen Windows-Benutzerprofil die Datei `%LOCALAPPDATA%\RustyIPScanner\language.txt` an. Sie enthält nur `de` oder `en`. Die Rückkehr zur Automatik entfernt diese Datei. Falls die Einstellung nicht gespeichert werden kann, gilt die Änderung nur für die aktuelle Sitzung. Die EXE bleibt ohne Installation nutzbar.

Die gewählte Sprache bestimmt die Beschriftungen in der Oberfläche, im CSV-Export und in kopierten Zeilen. Beide Sprachfassungen verwenden UTF-8 mit BOM und ein Semikolon als CSV-Trennzeichen. Wenn du Spalten anhand ihrer Überschrift importierst, wähle vor dem Export die vom Import erwartete Sprache.

## Schnellstart

1. Oben links den passenden Adapter und oben rechts das **Portprofil** auswählen. **Web** ist beim Programmstart voreingestellt. Die Auswahl gilt für die laufende Sitzung.
2. **Scan starten** oder **F5** drücken. Zunächst werden Geräte im direkt verbundenen privaten Netz gesucht. Anschließend prüft das Programm das gewählte TCP-Profil bei aktiven Treffern und auf dem eigenen PC. Reine Cache-Einträge werden ausgelassen. **Esc** stoppt die aktuelle Prüfung. Nach dem Abbruch bleibt die bisherige Ansicht erhalten. Der letzte vollständige Lauf bleibt die Vergleichsbasis.
3. Per Doppelklick auf eine Gerätezeile oder über **Eingabe** die Weboberfläche im Standardbrowser öffnen. Bei erreichbarem Port 443 wird HTTPS bevorzugt, bei ausschließlich erreichbarem Port 80 öffnet sich HTTP. Bei fehlender Webprüfung werden die beiden Verbindungen auf ausdrücklichen Doppelklick für dieses Gerät geprüft. Sind beide unerreichbar, erscheint die Portübersicht.
4. Über **Rechtsklick → Portprofil für diese IP prüfen** nur das ausgewählte Gerät nachprüfen. Die globale Profilwahl bleibt unverändert. **Rechtsklick → Portübersicht** oder ein Klick auf **+N** listet alle Einzelresultate auf. Dort wechselt **Zur Liste** zurück.
5. Mit **Strg+F** nach IP-Adresse, Name, MAC oder Hersteller filtern. Die Suchbegriffe `web`, `port:443`, `tcp:1433` und `PostgreSQL` filtern nach erfolgreichen Verbindungen. Spaltenköpfe sortieren. Im schmalen Fenster steht die Herstellerangabe unter Gerätedetails.
6. **CSV-Export** speichert alle gefilterten Zeilen in der angezeigten Reihenfolge. In der Portübersicht wird die komplette ausgewählte Tabelle dieses Geräts exportiert. Bei laufender Abfrage enthält die Datei den momentanen Zwischenstand. Die CSV nutzt UTF-8 mit BOM und Semikolon als Trennzeichen.

## MAC-Herstellererkennung

Die Zuordnung erfolgt vollständig offline. RustyIPScanner enthält 59.438 unterschiedliche MAC-Präfixe aus vier öffentlichen [IEEE-Registern](https://standards.ieee.org/products-programs/regauth/) mit [Stand vom 21.12.2026](../../assets/ieee.txt). Die EXE enthält die Datenbank und benötigt keine Zusatzdatei. Die Herstellerabfrage sendet keine MAC-Adressen an Dritte. Es findet kein automatischer Download statt.

| Register | Präfixlänge | Unterschiedliche Präfixe |
| --- | ---: | ---: |
| MA-L | 24 Bit | 40.753 |
| MA-M | 28 Bit | 6.750 |
| MA-S | 36 Bit | 7.360 |
| IAB | 36 Bit | 4.575 |

Wenn mehrere Präfixe passen, hat das längste Vorrang. Dadurch können zwei Geräte mit identischen ersten drei Adressbytes unterschiedlichen Organisationen zugeordnet werden. Die Zahl der Präfixe gibt keine Trefferquote für ein bestimmtes Netzwerk an.

- **Hersteller** zeigt einen lesbaren Kurznamen oder den Namen aus dem Register. Der registrierte Inhaber kann der Anbieter des Netzwerkadapters sein. Die Marke oder das Modell des Gesamtgeräts lässt sich daraus allein nicht bestimmen.
- **Rechtsklick → Gerätedetails** zeigt den vollständigen Namen, den Adressblock, das Register und seinen Stand. Bei mehrfach belegten Präfixen werden die hinterlegten Namen gemeinsam aufgeführt.
- **Strg+F** sucht sowohl im Kurznamen als auch im registrierten Namen. Du kannst MAC-Adressen mit Doppelpunkten, Bindestrichen, Punkten oder als zusammenhängende Hexadezimalzahl eingeben.
- **Lokal vergeben** kennzeichnet Adressen mit gesetztem U/L-Bit. Solche Adressen können beispielsweise von einem Gerät zufällig erzeugt worden sein. RustyIPScanner leitet daraus keinen Hersteller ab.
- **Private Registrierung** bedeutet, dass der Inhaber im IEEE-Register nicht veröffentlicht ist. **IEEE-Adressblock** erscheint bei einer übergeordneten IEEE-Zuteilung ohne genaueren Inhaber. **Unbekannt** steht für ein nicht gelistetes Präfix. Fehlt die MAC-Adresse selbst, bleibt die Herstelleranzeige leer.

## Oberflächeneinstellungen

- **Kompakt** ist beim Start aktiv. Die Gerätezeilen haben dabei mindestens 34 statt 44 logische Pixel Höhe. Die Schriftgröße bleibt gleich. In einer Fensterfläche von 1916 × 997 logischen Pixeln ohne Titelleiste haben 23 kompakte oder 17 normale Zeilen Platz. Durch die Windows-Anzeigeskalierung kann die Anzahl variieren.
- **Karte** zeigt oder verbirgt die Netzansicht. Ab 1260 × 650 logischen Pixeln steht die Karte mit den Gerätedetails rechts neben der Liste. Bei kleineren Fenstern rückt die Karte als schmaler Streifen über die Liste. Blende sie dort aus, um mehr Zeilen zu sehen.
- Ein Klick auf eine Zeile markiert das Gerät und zeigt in der Seitenleiste seine Daten und die erkannten TCP-Ports an. Ohne Auswahl zeigt die Leiste eine Vorschau des ersten sichtbaren Geräts. Ein Klick auf einen belegten Punkt in der Netzkarte hebt den Filter auf und springt zum Gerät.
- Die Spalten passen sich der verfügbaren Breite an. Bei wenig Platz findest du den Hersteller über **Rechtsklick → Gerätedetails**. Bei mehr Ports als Platz in der Zeile zeigt **+N** die Anzahl weiterer Treffer an. Die Kopiersymbole übernehmen die IP-Adresse in die Zwischenablage.
- Beide Ansichtsoptionen gelten für die laufende Sitzung und bleiben beim Adapterwechsel erhalten.

## Automatische TCP-Profile

| Profil | Enthaltene TCP-Ports |
| --- | --- |
| Aus | Keine automatische Portprüfung |
| Web | 443 HTTPS, 80 HTTP |
| Standard | Web sowie 22 SSH, 445 SMB, 631 IPP, 3389 RDP und 9100 RAW-Druck |
| Datenbanken | 1433 Microsoft SQL Server, 1521 Oracle Net, 3306 MySQL oder MariaDB, 5432 PostgreSQL und 3050 Firebird |
| Standard + DB | Alle zwölf Anschlüsse der beiden Profile |

Die Prüfung baut normale TCP-Verbindungen auf und schließt sie ohne Anmeldungen, Datenbankbefehle oder Protokollabfragen. Ein erreichbarer Port bestätigt nur die TCP-Verbindung. Der Dienstname bezeichnet die übliche Zuordnung. Dienste auf abweichenden oder dynamisch vergebenen Ports können fehlen.

**Abgelehnt** bedeutet, dass die Verbindung ausdrücklich zurückgewiesen wurde. **Zeitlimit** und **Fehler** erlauben keine verlässliche Aussage über einen geschlossenen Port. **Unklar** erscheint bei fehlenden Treffern und mindestens einer nicht abschließend beurteilbaren Prüfung. **Keine** bedeutet, dass alle geprüften Verbindungen abgelehnt wurden.

Sind 80 und 443 erreichbar, lassen sich beide Protokolle über das Kontextmenü einzeln öffnen. Der Browser erhält ausschließlich die numerische IPv4-Adresse mit festem HTTP- oder HTTPS-Schema. Die Browserprüfung von Zertifikaten bleibt unverändert. Ein erreichbarer TCP-Port garantiert keine funktionierende Weboberfläche.

## Alle Windows-Ports für eine einzelne IP

Über **Rechtsklick → Alle Windows-Ports auslesen** erhältst du die TCP-Listener und UDP-Bindungen für die ausgewählte IPv4-Adresse einschließlich der Bindungen auf 0.0.0.0. Jedes Ergebnis zeigt Protokoll, Port, übliche Zuordnung, Bindung und Prozess-ID. Die Liste ist unabhängig vom gewählten TCP-Profil.

- Auf **diesem PC** liest die App die lokalen Windows-Netzwerktabellen direkt.
- Für **andere verwaltete Windows-Rechner** erscheint eine Rückfrage mit der Zieladresse. Erst nach Bestätigung startet die lokale Windows PowerShell eine CIM-Sitzung über WinRM mit Kerberos. Das angemeldete Konto benötigt entsprechende Leserechte. Der DNS-Name darf nur die ausgewählte IPv4-Adresse zurückliefern. Auch ein zusätzlicher IPv6-Eintrag führt zum Abbruch. Windows wählt die Route für WinRM selbst. Das Gerät muss die Adresse selbst melden. Diese Abfrage nutzt DNS auch bei deaktivierter Namensauflösung der Geräteliste.
- Die App ändert weder die WinRM- noch die Firewallkonfiguration, fragt keine Kennwörter ab und schaltet bei einem Kerberos-Fehler auf kein anderes Anmeldeverfahren um.
- Die Liste zeigt Bindungen aus Sicht des Betriebssystems. Eine Firewall kann den Zugriff von außen blockieren. UDP-Bindungen können auch von Clients stammen. Loopback-Adressen, Bindungen anderer Adapter und reine IPv6-Einträge sind ausgenommen.

Die Funktion verwendet eine Windows-Inventarabfrage. Ein aktiver Test aller 65.535 TCP-Ports einer beliebigen Gegenstelle ist nicht enthalten. Für Drucker, Router, Linux-Systeme und andere Geräte ohne passende Windows-Verwaltung stehen die festen Verbindungsprofile zur Verfügung.

## Geräte und Netzwerkgrenzen

| Anzeige | Bedeutung |
| --- | --- |
| Antwort | Die IP hat im aktuellen Lauf auf ICMP geantwortet. |
| ARP | Windows führt den IPv4-Nachbarn am Ende des Scans als erreichbar. |
| Cache | Der Eintrag ist aus der Windows-Nachbartabelle bekannt. Seine aktuelle Erreichbarkeit ist unbestätigt. |
| Dieser PC | Der gewählte lokale Adapter wird direkt angezeigt. |
| Aktiv | Die Ansicht fasst Antwort, ARP und diesen PC zusammen. |
| Neu | Erstmals aktive IP oder geänderte bekannte MAC seit dem letzten vollständigen Lauf in dieser Sitzung. |

Eine leere Zelle belegt keine freie IP. Filterregeln, Ruhemodi und WLAN-Isolation können die Erkennung beeinträchtigen. Die Herstellererkennung benötigt eine MAC-Adresse aus der lokalen Windows-Netzwerktabelle. Eine IP-Adresse ist kein dauerhafter Gerätenachweis.

RustyIPScanner prüft den direkt verbundenen privaten IPv4-Bereich des ausgewählten Ethernet- oder WLAN-Adapters. Bei größeren Netzen ist der Abschnitt auf das eigene /24 begrenzt. Kleinere Netze werden anhand der Subnetzmaske berücksichtigt. Tatsächliche Netz- und Broadcast-Adressen sind ausgenommen. /31, /32, IPv6 und geroutete Netze sind nicht enthalten.

Die Geräteerkennung arbeitet mit höchstens 24 parallelen Windows-ICMP-Abfragen, die TCP-Prüfung mit bis zu sechs parallelen Verbindungsversuchen. Das Zeitlimit je Versuch beträgt im Modus Schnell 240 ms für ICMP und 450 ms für TCP. Im Modus Gründlich sind es 900 ms für ICMP und 1.250 ms für TCP. Die angezeigte Scanzeit bezieht sich auf die Geräteerkennung. Die separate Portprüfung und die Windows-Namensauflösung können anschließend weiterlaufen. Die tatsächliche Laufzeit hängt vom Netz und vom Antwortverhalten der Geräte ab.

Die optionale Namensauflösung verwendet den Windows-Resolver und kann Anfragen an die konfigurierten DNS-Server auslösen. Über das Reglersymbol kannst du sie für die Geräteliste abschalten. Geräte und Profile werden nur im Arbeitsspeicher gehalten. Die App speichert Listen nur bei einem manuell gewählten CSV-Export. Sie schreibt zunächst eine temporäre Datei im Zielordner und ersetzt die vorhandene CSV erst nach dem erfolgreichen Schreiben. Ein führendes Apostroph schützt formelähnliche Textfelder beim Export und Kopieren. Kundendaten in der Zwischenablage und in exportierten Listen sind gemäß den Vorgaben des Kunden zu behandeln.

## Tastatur

| Tasten | Funktion |
| --- | --- |
| F5, Esc | Scan starten oder stoppen. In der Detailansicht mit Esc zurückkehren. |
| Strg+P | Profilwahl für die Liste oder das ausgewählte Gerät in der Detailansicht |
| Strg+L | Adapter auswählen |
| Strg+Umschalt+L | Sprachauswahl öffnen |
| Strg+Komma | Optionen öffnen |
| Strg+F | Gerätesuche fokussieren |
| Strg+K | Kompakte Zeilen ein- oder ausschalten |
| Strg+M | Netzkarte und gegebenenfalls die Seitenleiste ein- oder ausblenden |
| Pfeiltasten oder Bild auf/ab | Zeile auswählen oder durch die Liste blättern |
| Strg+C | IP der ausgewählten Zeile kopieren, im Suchfeld die Textauswahl kopieren |
| Eingabe | Ohne Auswahl die erste sichtbare Zeile markieren, mit Auswahl die Weboberfläche öffnen oder prüfen |
| Strg+E | CSV-Export |
| F1 | Hilfe |

//! Keep deferred messages in one place. The original text is the stable
//! payload shared with the UI thread, never the translated display text.
macro_rules! catalog {
    ($($name:ident => ($de:literal, $en:literal)),+ $(,)?) => {
        $(pub const $name: &str = $de;)+
        pub(super) fn english(text: &str) -> &str {
            match text {
                $($name => $en,)+
                _ => text,
            }
        }

        #[cfg(test)]
        #[test]
        fn paired_messages_are_unique_and_complete() {
            let mut used = std::collections::BTreeSet::new();
            for key in [$($name),+] {
                assert!(used.insert(key));
                assert!(!english(key).is_empty());
                assert_ne!(key, english(key));
            }
        }
    };
}

catalog! {
    NO_WORKER => (
        "Kein Arbeitsthread verfügbar.",
        "No worker thread is available."
    ),
    INTERRUPTED => (
        "Die Abfrage wurde unerwartet beendet.",
        "The query ended unexpectedly."
    ),
    INVALID_NETWORK => (
        "Kein gültiges lokales Netz.",
        "No valid local network."
    ),
    ADAPTER_CHANGED => (
        "Adapter geändert. Bitte Netz neu auswählen.",
        "Adapter changed. Select the network again."
    ),
    ARP_UNAVAILABLE => (
        "ARP-Tabelle nicht verfügbar.",
        "ARP table unavailable."
    ),
    ICMP_UNAVAILABLE => (
        "Keine lokalen Pings möglich. Adapter und Systemrichtlinien prüfen.",
        "Local ping unavailable. Check your adapter and system policies."
    ),
    NETWORK_CHANGED => (
        "Netzwerkverbindung geändert. Bitte neu einlesen.",
        "Network connection changed. Refresh the adapter list."
    ),
    BUSY => (
        "Bitte die laufende Prüfung abschließen oder stoppen.",
        "Wait for the current check to finish or stop it."
    ),
    RESCAN => (
        "Zuerst einen aktuellen Scan für dieses Gerät durchführen.",
        "Run a new scan for this device first."
    ),
    STOPPING_PORTS => (
        "Portabfrage wird beendet …",
        "Stopping port check …"
    ),
    WEB_UNAVAILABLE => (
        "Keine Webverbindung auf TCP 443 oder 80.",
        "No web connection on TCP port 443 or 80."
    ),
    PORTS_DONE => (
        "Portprüfung abgeschlossen.",
        "Port check complete."
    ),
    BATCH_DONE => (
        "Portprüfung abgeschlossen. Doppelklick öffnet die verfügbare Weboberfläche.",
        "Port check complete. Double-click to open an available web interface."
    ),
    PORTS_CANCELLED => (
        "Portabfrage abgebrochen.",
        "Port check cancelled."
    ),
    PORTS_INTERRUPTED => (
        "Portabfrage unerwartet beendet.",
        "Port check ended unexpectedly."
    ),
    NO_ADAPTER => (
        "Kein aktiver LAN-Adapter.",
        "No active LAN adapter."
    ),
    NO_DEVICE => (
        "Kein passendes aktives Gerät am ausgewählten Adapter.",
        "No matching active device on the selected adapter."
    ),
    REFRESH_ADAPTER => (
        "Adapter geändert. Bitte neu einlesen.",
        "Adapter changed. Refresh the adapter list."
    ),
    START_FAILED => (
        "Hintergrundprüfung konnte nicht starten.",
        "Could not start the background check."
    ),
    RESPONSE_TOO_LARGE => (
        "Antwort der Windows-Verwaltung zu groß.",
        "The Windows management response is too large."
    ),
    BAD_RESPONSE => (
        "Keine gültige Antwort von der Windows-Verwaltung.",
        "No valid response from Windows management."
    ),
    TRAILING_DATA => (
        "Unerwartete Daten nach Ende der Portliste.",
        "Unexpected data after the end of the port list."
    ),
    BAD_PORT_ENTRY => (
        "Ungültiger Eintrag in der Windows-Portliste.",
        "Invalid entry in the Windows port list."
    ),
    INCOMPLETE_RESPONSE => (
        "Unvollständige Antwort von der Windows-Verwaltung.",
        "Incomplete response from Windows management."
    ),
    INCOMPLETE_TABLE => (
        "Unvollständige lokale Windows-Tabelle.",
        "The local Windows table is incomplete."
    ),
    NOT_DIRECT => (
        "Gerät ist auf diesem Adapter nicht direkt erreichbar.",
        "The device is not directly reachable on this adapter."
    ),
    LOCAL_TABLES => (
        "Die lokalen Windows-Porttabellen konnten nicht gelesen werden.",
        "Could not read the local Windows port tables."
    ),
    TIME_LIMIT => (
        "Windows kann die Laufzeit der Verwaltungsabfrage nicht begrenzen.",
        "Windows cannot limit the duration of the management query."
    ),
    CANCELLED => (
        "Abfrage abgebrochen.",
        "Query cancelled."
    ),
    NO_SYSTEM_DIR => (
        "Windows-Systemverzeichnis nicht verfügbar.",
        "Windows system directory unavailable."
    ),
    NO_POWERSHELL => (
        "Windows PowerShell ist nicht verfügbar.",
        "Windows PowerShell is unavailable."
    ),
    MONITOR_FAILED => (
        "Verwaltungsabfrage konnte nicht überwacht werden oder wurde abgebrochen.",
        "The management query could not be monitored or was cancelled."
    ),
    NO_PIPE => (
        "Antwortkanal nicht verfügbar.",
        "Response channel unavailable."
    ),
    UNREADABLE => (
        "Verwaltungsantwort nicht lesbar.",
        "Cannot read the management response."
    ),
    CHECK_WINRM => (
        "Windows-Abfrage beendet. WinRM und Netzwerkverbindung prüfen.",
        "Windows query ended. Check WinRM and your network connection."
    ),
    QUERY_FAILED => (
        "Abfrage der Windows-Verwaltung fehlgeschlagen.",
        "Windows management query failed."
    ),
    INVALID_RESPONSE => (
        "Ungültige Verwaltungsantwort.",
        "Invalid management response."
    ),
    DNS_MISMATCH => (
        "DNS-Ziel mehrdeutig oder abweichend. Auch IPv6-Einträge prüfen.",
        "DNS target ambiguous or mismatched. Check IPv6 records as well."
    ),
    ADDRESS_MISMATCH => (
        "Die IP-Adresse gehört laut Windows-Verwaltung nicht zu diesem Rechner.",
        "Windows management reports that this IP address does not belong to this computer."
    ),
    CHECK_ACCESS => (
        "Abfrage fehlgeschlagen. Windows, WinRM, Kerberos und Leserechte prüfen.",
        "Query failed. Check Windows, WinRM, Kerberos and read permissions."
    ),
    BAD_CSV_NAME => (
        "Bitte einen regulären CSV-Dateinamen angeben.",
        "Please enter a valid CSV file name."
    ),
    BAD_FILE => (
        "Bitte eine reguläre Datei auswählen.",
        "Please select a regular file."
    ),
    NO_TEMP_FILE => (
        "Keine freie temporäre Datei verfügbar.",
        "No temporary file name available."
    ),
}

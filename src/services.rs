//! Fixed, opt-in connection checks for known adjacent devices, and read-only Windows inventory.
use crate::i18n::{messages as msg, tr};
use crate::model::{ip, Adapter, Ip};
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
    mpsc::{self, Receiver},
    Arc,
};
use std::thread;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    #[default]
    Off,
    Web,
    Standard,
    Database,
    Both,
}
impl Profile {
    pub const SET: [Self; 5] = [
        Self::Off,
        Self::Web,
        Self::Standard,
        Self::Database,
        Self::Both,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Off => tr("Aus", "Off"),
            Self::Web => "Web",
            Self::Standard => "Standard",
            Self::Database => tr("Datenbanken", "Databases"),
            Self::Both => "Standard + DB",
        }
    }
    pub fn targets(self) -> &'static [u16] {
        match self {
            Self::Off => &[],
            Self::Web => &[443, 80],
            Self::Standard => &[443, 80, 22, 445, 631, 3389, 9100],
            Self::Database => &[1433, 1521, 3306, 5432, 3050],
            Self::Both => &[
                443, 80, 22, 445, 631, 3389, 9100, 1433, 1521, 3306, 5432, 3050,
            ],
        }
    }
    pub fn description(self) -> String {
        if self == Self::Off {
            return tr(
                "Aus   ·   nur Geräte erkennen",
                "Off   ·   device discovery only",
            )
            .into();
        }
        format!("{}   ·   {}", self.name(), numbers(self.targets()))
    }
}
pub fn numbers(v: &[u16]) -> String {
    v.iter()
        .map(|p| p.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}
pub fn hint(port: u16, udp: bool) -> &'static str {
    if udp {
        return match port {
            53 => "DNS",
            67 | 68 => "DHCP",
            123 => "NTP",
            161 => "SNMP",
            5353 => "mDNS",
            _ => "–",
        };
    }
    match port {
        80 => "HTTP",
        443 => "HTTPS",
        22 => "SSH",
        445 => "SMB",
        631 => "IPP",
        3389 => "RDP",
        9100 => tr("RAW-Druck", "RAW printing"),
        1433 => "Microsoft SQL Server",
        1521 => "Oracle Net",
        3306 => "MySQL / MariaDB",
        5432 => "PostgreSQL",
        3050 => "Firebird",
        53 => "DNS",
        5985 => "WinRM HTTP",
        5986 => "WinRM HTTPS",
        _ => "–",
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    Open,
    Rejected,
    Timeout,
    Error,
    Pending,
    Cancelled,
}
impl Check {
    pub fn label(self) -> &'static str {
        match self {
            Self::Open => tr("Erreichbar", "Reachable"),
            Self::Rejected => tr("Abgelehnt", "Refused"),
            Self::Timeout => tr("Zeitlimit", "Timeout"),
            Self::Error => tr("Fehler", "Error"),
            Self::Pending => tr("Ausstehend", "Pending"),
            Self::Cancelled => tr("Abgebrochen", "Cancelled"),
        }
    }
}
#[derive(Default, Debug, Clone)]
pub struct Report {
    pub profile: Profile,
    pub results: Vec<(u16, Check)>,
}
impl Report {
    pub fn init(p: Profile) -> Self {
        Self {
            profile: p,
            results: p.targets().iter().map(|&n| (n, Check::Pending)).collect(),
        }
    }
    pub fn update(&mut self, port: u16, check: Check) {
        if let Some((_, s)) = self.results.iter_mut().find(|(p, _)| *p == port) {
            *s = check
        }
    }
    pub fn cancel(&mut self) {
        for (_, s) in &mut self.results {
            if *s == Check::Pending {
                *s = Check::Cancelled
            }
        }
    }
    pub fn profile_label(&self) -> &'static str {
        if self.profile == Profile::Database
            && self.results.iter().any(|&(n, _)| matches!(n, 80 | 443))
        {
            tr("Datenbanken + Web", "Databases + Web")
        } else {
            self.profile.name()
        }
    }
    pub fn has(&self, port: u16) -> bool {
        self.results.contains(&(port, Check::Open))
    }
    pub fn pending(&self) -> bool {
        self.results.iter().any(|&(_, s)| s == Check::Pending)
    }
    pub fn open(&self) -> Vec<u16> {
        let mut r = self
            .results
            .iter()
            .filter_map(|&(p, c)| (c == Check::Open).then_some(p))
            .collect::<Vec<_>>();
        r.sort_unstable();
        r
    }
    pub fn searchable(&self) -> String {
        self.open()
            .into_iter()
            .map(|p| match p {
                9100 => " 9100 RAW-Druck RAW printing ".to_owned(),
                _ => format!(" {p} {} ", hint(p, false)),
            })
            .collect::<String>()
            .to_lowercase()
    }
    pub fn summary(&self) -> String {
        self.results
            .iter()
            .map(|(p, c)| format!("{p} {}", c.label()))
            .collect::<Vec<_>>()
            .join(" | ")
    }
    pub fn url(&self, addr: Ip, prefer: Option<u16>) -> Option<String> {
        if !std::net::Ipv4Addr::from(addr).is_private() {
            return None;
        }
        let port = prefer.unwrap_or(if self.has(443) { 443 } else { 80 });
        if !self.has(port) {
            return None;
        }
        let protocol = match port {
            443 => "https",
            80 => "http",
            _ => return None,
        };
        Some(format!("{protocol}://{}/", ip(addr)))
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Listener {
    pub udp: bool,
    pub port: u16,
    pub any: bool,
    pub pid: u32,
}
impl Listener {
    pub fn proto(self) -> &'static str {
        if self.udp {
            "UDP"
        } else {
            "TCP"
        }
    }
    pub fn binding(self, addr: Ip) -> String {
        if self.any {
            "0.0.0.0".into()
        } else {
            ip(addr)
        }
    }
    pub fn description(self) -> &'static str {
        if self.udp {
            tr("Gebunden", "Bound")
        } else {
            tr("Lauschend", "Listening")
        }
    }
}
#[derive(Clone, Debug)]
pub enum Page {
    Profile,
    Loading,
    Table(Vec<Listener>),
    Error(&'static str),
}
#[derive(Clone, Debug)]
pub struct Detail {
    pub ip: Ip,
    pub page: Page,
    pub offset: usize,
}
impl Detail {
    pub fn profile(ip: Ip) -> Self {
        Self {
            ip,
            page: Page::Profile,
            offset: 0,
        }
    }
    pub fn len(&self, report: &Report) -> usize {
        match &self.page {
            Page::Table(t) => t.len(),
            Page::Profile => report.results.len(),
            _ => 0,
        }
    }
    pub fn csv(&self, r: &Report) -> Option<String> {
        let addr = ip(self.ip);
        match &self.page {
            Page::Table(rows) => {
                let mut s = String::from(tr(
                    "\u{feff}IP-Adresse;Protokoll;Port;Zuordnung;Bindung;PID;Status\r\n",
                    "\u{feff}IP address;Protocol;Port;Typical service;Binding;PID;Status\r\n",
                ));
                for &l in rows {
                    s.push_str(&format!(
                        "{addr};{};{};{};{};{};{}\r\n",
                        l.proto(),
                        l.port,
                        hint(l.port, l.udp),
                        l.binding(self.ip),
                        l.pid,
                        l.description()
                    ));
                }
                Some(s)
            }
            Page::Profile if !r.results.is_empty() => {
                let mut s = String::from(tr(
                    "\u{feff}IP-Adresse;Protokoll;Port;Zuordnung;Profil;Verbindung\r\n",
                    "\u{feff}IP address;Protocol;Port;Typical service;Profile;Connection\r\n",
                ));
                for &(p, check) in &r.results {
                    s.push_str(&format!(
                        "{addr};TCP;{p};{};{};{}\r\n",
                        hint(p, false),
                        r.profile_label(),
                        check.label()
                    ));
                }
                Some(s)
            }
            _ => None,
        }
    }
}
pub type Inventory = Result<Vec<Listener>, &'static str>;
pub type Cancel = Arc<AtomicBool>;
pub trait Client: Send + Sync + 'static {
    fn valid(&self, ad: &Adapter) -> bool;
    fn check(&self, ad: &Adapter, addr: Ip, port: u16, slow: bool) -> Check;
    fn inventory(&self, ad: &Adapter, addr: Ip, stop: &Cancel) -> Inventory;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    Batch,
    Single(Ip),
    Listeners(Ip),
}
pub enum Event {
    Port(Ip, u16, Check),
    Table(Ip, Inventory),
    Done,
    Failed(&'static str),
}
pub struct Worker {
    pub inbox: Receiver<Event>,
    pub stop: Cancel,
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed)
    }
}
impl Worker {
    pub fn launch(
        client: Arc<dyn Client>,
        ad: Adapter,
        mode: Task,
        ips: Vec<Ip>,
        profile: Profile,
        slow: bool,
    ) -> Result<Self, &'static str> {
        let Some(r) = ad.range() else {
            return Err(msg::NO_ADAPTER);
        };
        if ips.is_empty()
            || ips.len() > r.len()
            || !ips.iter().all(|&i| r.has(i))
            || matches!(mode,Task::Single(i)|Task::Listeners(i) if ips!=[i])
        {
            return Err(msg::NO_DEVICE);
        }
        let stop = Arc::new(AtomicBool::new(false));
        let cancelled = stop.clone();
        let (tx, inbox) = mpsc::channel();
        thread::Builder::new()
            .name("Dienste".into())
            .spawn(move || {
                if cancelled.load(Relaxed) {
                    let _ = tx.send(Event::Done);
                    return;
                }
                if !client.valid(&ad) {
                    let _ = tx.send(Event::Failed(msg::REFRESH_ADAPTER));
                    return;
                }
                if let Task::Listeners(i) = mode {
                    let result = client.inventory(&ad, i, &cancelled);
                    if !cancelled.load(Relaxed) {
                        let _ = tx.send(Event::Table(i, result));
                    }
                } else {
                    let ports = profile.targets();
                    let next = AtomicUsize::new(0);
                    let worker = || {
                        while !cancelled.load(Relaxed) {
                            let k = next.fetch_add(1, Relaxed);
                            if k >= ports.len() * ips.len() {
                                break;
                            }
                            let i = ips[k / ports.len()];
                            let p = ports[k % ports.len()];
                            let c = client.check(&ad, i, p, slow);
                            if tx.send(Event::Port(i, p, c)).is_err() {
                                break;
                            }
                        }
                    };
                    thread::scope(|s| {
                        for _ in 1..(ports.len() * ips.len()).min(6) {
                            if thread::Builder::new().spawn_scoped(s, worker).is_err() {
                                break;
                            }
                        }
                        worker()
                    });
                }
                if !cancelled.load(Relaxed) && !client.valid(&ad) {
                    let _ = tx.send(Event::Failed(msg::NETWORK_CHANGED));
                    return;
                }
                let _ = tx.send(Event::Done);
            })
            .map_err(|_| msg::START_FAILED)?;
        Ok(Self { inbox, stop })
    }
}
/// Parse only the numeric, explicitly versioned protocol produced by the read-only CIM query.
pub const MAX_INVENTORY_BYTES: usize = 8 * 1024 * 1024;
pub fn parse_remote(data: &str, addr: Ip) -> Inventory {
    if data.len() > MAX_INVENTORY_BYTES {
        return Err(msg::RESPONSE_TOO_LARGE);
    }
    let mut lines = data.lines();
    if lines.next() != Some("RUSTYIPSCANNER1") {
        return Err(msg::BAD_RESPONSE);
    }
    let mut rows = Vec::new();
    let address = ip(addr);
    for line in lines.by_ref() {
        if line == "OK" {
            if lines.next().is_some() {
                return Err(msg::TRAILING_DATA);
            }
            rows.sort_unstable();
            rows.dedup();
            return Ok(rows);
        }
        let mut cols = line.split('|');
        let fail = msg::BAD_PORT_ENTRY;
        let udp = match cols.next() {
            Some("T") => false,
            Some("U") => true,
            _ => return Err(fail),
        };
        let port = cols
            .next()
            .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|s| s.parse::<u16>().ok())
            .filter(|p| *p != 0)
            .ok_or(fail)?;
        let any = match cols.next() {
            Some("0.0.0.0") => true,
            Some(s) if s == address => false,
            _ => return Err(fail),
        };
        let pid = cols
            .next()
            .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|s| s.parse().ok())
            .ok_or(fail)?;
        if cols.next().is_some() || rows.len() >= 200000 {
            return Err(fail);
        }
        rows.push(Listener {
            udp,
            port,
            any,
            pid,
        });
    }
    Err(msg::INCOMPLETE_RESPONSE)
}

/// DWORD layout of the Windows IPv4 OWNER_PID tables. Filter out loopback and other NICs.
pub fn decode_local(buf: &[u32], stride: usize, udp: bool, addr: Ip) -> Inventory {
    if stride != (if udp { 3 } else { 6 })
        || buf.is_empty()
        || buf[0] as usize > (buf.len() - 1) / stride
    {
        return Err(msg::INCOMPLETE_TABLE);
    }
    let mut rows = Vec::new();
    for row in buf[1..].chunks_exact(stride).take(buf[0] as usize) {
        if !udp && row[0] != 2 {
            continue;
        }
        let address = u32::from_be(row[if udp { 0 } else { 1 }]);
        if address != 0 && address != addr {
            continue;
        }
        let port = u16::from_be(row[if udp { 1 } else { 2 }] as u16);
        if port != 0 {
            rows.push(Listener {
                udp,
                port,
                any: address == 0,
                pid: row[stride - 1],
            });
        }
    }
    Ok(rows)
}

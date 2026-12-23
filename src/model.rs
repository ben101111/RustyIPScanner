use crate::i18n::tr;
use crate::services::{numbers, Report};
use std::{collections::BTreeMap, net::Ipv4Addr};
pub type Ip = u32; // Big-endian numeric order, independent of host byte order
pub type Mac = [u8; 6];
pub fn ip(v: Ip) -> String {
    Ipv4Addr::from(v).to_string()
}
pub fn mac(bytes: Option<Mac>) -> String {
    match bytes {
        Some([a, b, c, d, e, f]) => format!("{a:02X}:{b:02X}:{c:02X}:{d:02X}:{e:02X}:{f:02X}"),
        None => String::new(),
    }
}
pub use crate::registry::vendor;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adapter {
    pub index: u32,
    pub name: String,
    pub addr: Ip,
    pub prefix: u8,
    pub gateway: Option<Ip>,
    pub mac: Option<Mac>,
    pub wifi: bool,
    pub metric: u32,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Range {
    pub start: Ip,
    pub end: Ip,
    pub base: Ip,
    pub prefix: u8,
}
impl Range {
    pub fn len(self) -> usize {
        (self.end - self.start + 1) as usize
    }
    pub fn has(self, i: Ip) -> bool {
        (self.start..=self.end).contains(&i)
    }
    pub fn cidr(self) -> String {
        format!("{}/{}", ip(self.base), self.prefix)
    }
}
impl Adapter {
    pub fn range(&self) -> Option<Range> {
        if !Ipv4Addr::from(self.addr).is_private() || !(1..=30).contains(&self.prefix) {
            return None;
        }
        let actual = u32::MAX << (32 - self.prefix);
        let prefix = self.prefix.max(24);
        let mask = u32::MAX << (32 - prefix);
        let base = self.addr & mask;
        let start = base.max((self.addr & actual) + 1);
        let end = (base | !mask).min((self.addr | !actual) - 1);
        if !(start..=end).contains(&self.addr) {
            return None;
        }
        Some(Range {
            start,
            end,
            base,
            prefix,
        })
    }
    pub fn same_lan(&self, o: &Self) -> bool {
        self.index == o.index
            && self.addr == o.addr
            && self.prefix == o.prefix
            && self.mac == o.mac
            && self.gateway == o.gateway
    }
}
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum State {
    Local,
    Ping,
    Arp,
    Cache,
}
impl State {
    pub fn title(self) -> &'static str {
        match self {
            Self::Local => tr("Dieser PC", "This PC"),
            Self::Ping => tr("Antwort", "Reply"),
            Self::Arp => "ARP",
            Self::Cache => "Cache",
        }
    }
}
#[derive(Clone, Debug)]
pub struct Device {
    pub addr: Ip,
    pub name: String,
    pub mac: Option<Mac>,
    pub state: State,
    pub ms: Option<u32>,
    pub gw: bool,
    pub fresh: bool,
    pub report: Report,
}
impl Device {
    pub fn new(addr: Ip, state: State, mac: Option<Mac>, gw: bool) -> Self {
        Self {
            addr,
            name: String::new(),
            mac,
            state,
            ms: None,
            gw,
            fresh: false,
            report: Report::default(),
        }
    }
    pub fn label(&self) -> &str {
        if !self.name.is_empty() {
            &self.name
        } else if self.gw {
            "Gateway"
        } else if self.state == State::Local {
            tr("Dieser PC", "This PC")
        } else {
            ""
        }
    }
    pub fn time(&self) -> String {
        match self.ms {
            Some(0) => "<1 ms".into(),
            Some(ms) => format!("{ms} ms"),
            _ => String::new(),
        }
    }
    pub fn matches(&self, q: &str) -> bool {
        if q.is_empty() {
            return true;
        }
        let manufacturer = crate::registry::identify(self.mac);
        let data = format!(
            "{} {} {} {} {} {} {} {} {}",
            ip(self.addr),
            self.label(),
            mac(self.mac),
            manufacturer.label,
            manufacturer.original,
            manufacturer.english_label(),
            // Index both languages so an active filter survives a live switch.
            match self.state {
                State::Local => "dieser pc this pc",
                State::Ping => "antwort reply",
                _ => self.state.title(),
            },
            if self.gw { "gateway" } else { "" },
            if self.fresh { "neu new" } else { "" }
        )
        .to_lowercase();
        let services = self.report.searchable();
        q.split_whitespace().all(|word| {
            if let Some(port) = word
                .strip_prefix("port:")
                .or_else(|| word.strip_prefix("tcp:"))
            {
                return port.parse::<u16>().is_ok_and(|p| self.report.has(p));
            }
            if word == "web" {
                return self.report.has(80) || self.report.has(443);
            }
            if word.bytes().all(|b| b.is_ascii_digit())
                && word.len() >= 3
                && word
                    .parse::<u16>()
                    .is_ok_and(|p| crate::services::Profile::Both.targets().contains(&p))
            {
                return word.parse::<u16>().is_ok_and(|p| self.report.has(p));
            }
            services.contains(word)
                || data.contains(word)
                || (word.len() >= 4
                    && mac(self.mac)
                        .replace(':', "")
                        .to_ascii_lowercase()
                        .contains(&word.replace([':', '-', '.'], ""))
                    && word.chars().any(|c| c.is_ascii_hexdigit()))
        })
    }
    pub fn row(&self) -> [String; 11] {
        [
            ip(self.addr),
            self.name.clone(),
            mac(self.mac),
            vendor(self.mac).into(),
            self.state.title().into(),
            self.ms.map(|x| x.to_string()).unwrap_or_default(),
            if self.gw {
                tr("Ja", "Yes")
            } else {
                tr("Nein", "No")
            }
            .into(),
            if self.fresh {
                tr("Ja", "Yes")
            } else {
                tr("Nein", "No")
            }
            .into(),
            if self.report.results.is_empty() {
                String::new()
            } else {
                self.report.profile_label().into()
            },
            numbers(&self.report.open()),
            self.report.summary(),
        ]
    }
}
pub type Devices = BTreeMap<Ip, Device>;
pub fn mark_new(d: &mut Device, old: &Option<Devices>) {
    d.fresh = d.state != State::Cache
        && d.state != State::Local
        && old.as_ref().is_some_and(|prev| {
            prev.get(&d.addr).is_none_or(|p| {
                p.state == State::Cache || matches!((d.mac,p.mac),(Some(a),Some(b)) if a!=b)
            })
        });
}
pub fn merge(devs: &mut Devices, mut d: Device, old: &Option<Devices>) {
    if let Some(p) = devs.get(&d.addr) {
        if d.mac.is_none()
            || (d.state == State::Cache && p.state != State::Cache && p.mac.is_some())
        {
            d.mac = p.mac
        }
        if p.state < d.state {
            d.state = p.state;
            d.ms = p.ms;
        }
        if d.name.is_empty() && (p.mac.is_none() || p.mac == d.mac) {
            d.name = p.name.clone()
        }
    }
    mark_new(&mut d, old);
    devs.insert(d.addr, d);
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Filter {
    #[default]
    All,
    Active,
    Cache,
    New,
}
impl Filter {
    pub fn accepts(self, d: &Device) -> bool {
        match self {
            Self::All => true,
            Self::Active => d.state != State::Cache,
            Self::Cache => d.state == State::Cache,
            Self::New => d.fresh,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Column {
    #[default]
    Address,
    Name,
    Mac,
    Vendor,
    Ports,
    Status,
    Time,
}
impl Column {
    pub fn title(self) -> &'static str {
        match self {
            Self::Address => tr("IP-Adresse", "IP address"),
            Self::Name => tr("Gerätename", "Device name"),
            Self::Mac => tr("MAC-Adresse", "MAC address"),
            Self::Vendor => tr("Hersteller", "Vendor"),
            Self::Ports => tr("TCP-Ports", "TCP ports"),
            Self::Status => "Status",
            Self::Time => "Ping",
        }
    }
}
#[derive(Default)]
pub struct View {
    pub devices: Devices,
    pub query: String,
    pub filter: Filter,
    pub sort: Column,
    pub descending: bool,
    pub offset: usize,
    pub selected: Option<Ip>,
}
impl View {
    pub fn visible(&self) -> Vec<Ip> {
        let mut ids: Vec<_> = self
            .devices
            .values()
            .filter(|d| self.filter.accepts(d) && d.matches(&self.query))
            .map(|d| d.addr)
            .collect();
        if self.sort != Column::Address {
            ids.sort_by(|a, b| {
                let (a, b) = (&self.devices[a], &self.devices[b]);
                match self.sort {
                    Column::Address => a.addr.cmp(&b.addr),
                    Column::Name => a.label().to_lowercase().cmp(&b.label().to_lowercase()),
                    Column::Mac => a.mac.cmp(&b.mac),
                    Column::Vendor => vendor(a.mac).cmp(vendor(b.mac)),
                    Column::Status => a.state.cmp(&b.state),
                    Column::Ports => b
                        .report
                        .open()
                        .len()
                        .cmp(&a.report.open().len())
                        .then_with(|| a.report.open().cmp(&b.report.open())),
                    Column::Time => a.ms.unwrap_or(u32::MAX).cmp(&b.ms.unwrap_or(u32::MAX)),
                }
            });
        }
        if self.descending {
            ids.reverse()
        }
        ids
    }
    pub fn csv(&self) -> String {
        let mut s =
            tr("\u{FEFF}IP-Adresse;Gerätename;MAC-Adresse;Hersteller;Status;Ping (ms);Gateway;Neu;Profil;TCP erreichbar;TCP-Prüfungen\r\n",
                   "\u{FEFF}IP address;Device name;MAC address;Vendor;Status;Ping (ms);Gateway;New;Profile;Reachable TCP ports;TCP checks\r\n")
                .to_string();
        for a in self.visible() {
            let line = self.devices[&a]
                .row()
                .map(|f| {
                    format!(
                        "\"{}\"",
                        crate::export::spreadsheet_cell(&f).replace('"', "\"\"")
                    )
                })
                .join(";");
            s.push_str(&line);
            s.push_str("\r\n");
        }
        s
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn a(s: &str, n: u8) -> Adapter {
        Adapter {
            addr: s.parse::<Ipv4Addr>().unwrap().into(),
            prefix: n,
            index: 1,
            name: String::new(),
            mac: None,
            gateway: None,
            wifi: false,
            metric: 1,
        }
    }
    #[test]
    fn local_only() {
        for s in [
            "1.1.1.1",
            "127.0.0.1",
            "169.254.1.3",
            "172.32.0.5",
            "100.65.0.1",
            "192.0.2.33",
            "192.168.3.0",
            "10.3.4.255",
        ] {
            assert_eq!(a(s, 24).range(), None)
        }
        for p in [0, 31, 32, 33, 255] {
            assert_eq!(a("10.2.3.4", p).range(), None)
        }
    }
    #[test]
    fn changed_gateway_invalidates_the_selected_network() {
        let ad = a("192.168.10.2", 24);
        let mut changed = ad.clone();
        changed.gateway = Some(0xc0a80afe);
        assert!(!ad.same_lan(&changed));
        assert!(ad.same_lan(&ad.clone()));
    }
    #[test]
    fn subnet_bounds() {
        for p in 1..=30 {
            for i in 0..=255 {
                let mut ad = a("192.168.1.0", p);
                ad.addr += i;
                if let Some(r) = ad.range() {
                    assert!(r.len() <= 256);
                    assert!(r.has(ad.addr));
                    for j in [r.start, r.end] {
                        assert_eq!(j >> 8, ad.addr >> 8);
                        assert!(Ipv4Addr::from(j).is_private());
                        let mask = !0u32 << (32 - p);
                        assert_eq!(j & mask, ad.addr & mask);
                        assert_ne!(j & !mask, 0);
                        assert_ne!(j & !mask, !mask);
                    }
                }
            }
        }
        assert_eq!(a("172.22.1.129", 25).range().unwrap().len(), 126);
        assert_eq!(a("10.0.0.22", 30).range().unwrap().len(), 2);
        assert_eq!(a("10.0.0.22", 24).range().unwrap().len(), 254);
        let r = a("10.4.3.22", 16).range().unwrap();
        assert_eq!(r.len(), 256);
        assert_eq!(ip(r.start), "10.4.3.0");
        assert_eq!(ip(r.end), "10.4.3.255");
    }
    #[test]
    fn cache_cannot_override_response() {
        let mut dev = Devices::new();
        let prev = Some(Devices::new());
        let mut d = Device::new(1, State::Ping, None, false);
        d.ms = Some(7);
        merge(&mut dev, d, &prev);
        merge(
            &mut dev,
            Device::new(1, State::Cache, Some([4; 6]), false),
            &prev,
        );
        assert_eq!(dev[&1].state, State::Ping);
        assert_eq!(dev[&1].ms, Some(7));
        assert_eq!(dev[&1].mac, Some([4; 6]));
        assert!(dev[&1].fresh);
        let old = Some(dev.clone());
        merge(
            &mut dev,
            Device::new(1, State::Arp, Some([4; 6]), false),
            &old,
        );
        assert!(!dev[&1].fresh);
        merge(
            &mut dev,
            Device::new(1, State::Ping, Some([8; 6]), false),
            &old,
        );
        assert!(dev[&1].fresh);
    }
    #[test]
    fn csv_filter() {
        let mut v = View::default();
        for i in [3, 20, 104] {
            let mut d = Device::new(i, State::Cache, None, false);
            d.name = " =A1;\"test\"\n".into();
            v.devices.insert(i, d);
        }
        assert_eq!(v.visible(), [3, 20, 104]);
        v.query = "0.0.0.20".into();
        let c = v.csv();
        assert!(c.starts_with('\u{feff}'));
        assert!(c.contains("\"' =A1;\"\"test\"\" \""));
        assert_eq!(c.lines().count(), 2);
        v.filter = Filter::Active;
        assert!(v.visible().is_empty());
    }
}

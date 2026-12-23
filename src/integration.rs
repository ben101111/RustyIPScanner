//! Tests use only in-memory fixtures. No network API is called.
use crate::{app::App, engine::*, model::*, ui::*};
use std::sync::{
    atomic::{AtomicUsize, Ordering::SeqCst},
    Arc,
};
use std::thread;
use std::time::{Duration, Instant};
const BASE: u32 = 0xc0a80200;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Mixed,
    RouteError,
    NoIcmp,
    Slow,
    Delay,
    Lost,
}
struct TestLan {
    calls: AtomicUsize,
    parallel: AtomicUsize,
    peak: AtomicUsize,
    passes: AtomicUsize,
    mode: Mode,
}
struct Handle(Arc<TestLan>);
impl Network for Arc<TestLan> {
    type Handle = Handle;
    fn online(&self, _: &Adapter) -> bool {
        self.mode != Mode::Lost || self.calls.load(SeqCst) == 0
    }
    fn neighbors(&self, _: &Adapter) -> Result<Vec<Device>, ()> {
        let count = self.passes.fetch_add(1, SeqCst);
        let active = Device::new(BASE + 4, State::Arp, Some([4; 6]), false);
        let outdated = Device::new(BASE + 8, State::Arp, Some([8; 6]), false);
        let gw = Device::new(BASE + 1, State::Arp, Some([0xbc, 5, 0x43, 1, 1, 1]), true);
        Ok(if count == 0 {
            vec![active, gw, outdated]
        } else {
            vec![active, gw]
        })
    }
    fn open(&self) -> Option<Handle> {
        if self.mode == Mode::NoIcmp {
            None
        } else {
            Some(Handle(self.clone()))
        }
    }
}
impl Echo for Handle {
    fn check(&self, _: &Adapter, addr: Ip, timeout: u32) -> Result<Option<u32>, ()> {
        let l = &self.0;
        l.calls.fetch_add(1, SeqCst);
        let n = l.parallel.fetch_add(1, SeqCst) + 1;
        l.peak.fetch_max(n, SeqCst);
        if l.mode == Mode::Slow {
            thread::sleep(Duration::from_millis(timeout as u64))
        }
        if l.mode == Mode::Delay {
            thread::sleep(Duration::from_millis(12))
        }
        l.parallel.fetch_sub(1, SeqCst);
        if l.mode == Mode::RouteError && addr == BASE + 6 {
            return Err(());
        }
        Ok((l.mode != Mode::Slow && addr == BASE + 1).then_some(2))
    }
}
fn start(mode: Mode) -> (App, Arc<TestLan>) {
    let l = Arc::new(TestLan {
        calls: 0.into(),
        parallel: 0.into(),
        peak: 0.into(),
        passes: 0.into(),
        mode,
    });
    let mut a = App::new(|i| format!("ip-{}", i & 255));
    let ad = Adapter {
        index: 2,
        name: "Simuliert".into(),
        addr: BASE + 15,
        prefix: 24,
        gateway: Some(BASE + 1),
        mac: None,
        wifi: false,
        metric: 10,
    };
    let local = Device::new(ad.addr, State::Local, None, false);
    a.choose(Some(ad), vec![local.clone()]);
    a.start(l.clone(), local);
    (a, l)
}
fn drain(a: &mut App) {
    let t = Instant::now();
    while a.ui.busy() || a.ui.pending > 0 {
        assert!(t.elapsed() < Duration::from_secs(12));
        a.tick("12:00:00");
        thread::sleep(Duration::from_millis(2));
    }
}
#[test]
fn pipeline_with_resolver_and_cache() {
    let (mut a, l) = start(Mode::Mixed);
    drain(&mut a);
    assert_eq!(l.calls.load(SeqCst), 253);
    assert_eq!(a.ui.done, 254);
    assert_eq!(a.ui.phase, Phase::Finished);
    let d = &a.ui.view.devices;
    assert_eq!(d.len(), 4);
    assert_eq!(d[&(BASE + 1)].state, State::Ping);
    assert_eq!(d[&(BASE + 1)].name, "ip-1");
    assert_eq!(vendor(d[&(BASE + 1)].mac), "AVM / FRITZ!");
    assert_eq!(d[&(BASE + 8)].state, State::Cache);
    assert_eq!(d[&(BASE + 4)].state, State::Arp);
    assert!(d[&(BASE + 8)].name.is_empty());
    a.filter(Filter::Active);
    assert_eq!(a.ui.view.visible().len(), 3);
    a.search("BC-05-43".into());
    assert_eq!(a.ui.view.visible(), [BASE + 1]);
}
#[test]
fn incomplete_routes() {
    let (mut a, _) = start(Mode::RouteError);
    drain(&mut a);
    assert_eq!(a.ui.warning, Some(crate::i18n::Warning::Incomplete(1)));
    assert_eq!(a.ui.done, 253);
    assert!(!a.ui.checked[6]);
}
#[test]
fn no_icmp() {
    let (mut a, _) = start(Mode::NoIcmp);
    drain(&mut a);
    assert_eq!(a.ui.phase, Phase::Failed);
    assert_eq!(a.ui.done, 1);
}
#[test]
fn adapter_changed() {
    let (mut a, _) = start(Mode::Lost);
    drain(&mut a);
    assert_eq!(a.ui.phase, Phase::Failed);
    assert!(a.ui.warning.unwrap().text().contains("geändert"));
}
#[test]
fn stop_mid_scan() {
    let (mut a, l) = start(Mode::Delay);
    let t = Instant::now();
    while l.calls.load(SeqCst) == 0 {
        assert!(t.elapsed() < Duration::from_secs(2));
        thread::yield_now();
    }
    a.stop_scan();
    drain(&mut a);
    assert_eq!(a.ui.phase, Phase::Stopped);
    assert!(l.calls.load(SeqCst) < 253);
}
#[test]
fn simulated_timeout_load() {
    let (mut a, l) = start(Mode::Slow);
    drain(&mut a);
    let peak = l.peak.load(SeqCst);
    assert!((2..=24).contains(&peak));
    assert_eq!(l.calls.load(SeqCst), 253);
    assert_eq!(a.ui.done, 254);
    println!(
        "253 simulated 240 ms waits, max overlapping {peak}, elapsed {:.3} s",
        a.ui.seconds
    );
}
use crate::services::*;
use std::sync::Mutex;
#[derive(Default)]
struct FakePorts {
    requests: Mutex<Vec<(Ip, u16)>>,
    inventory_calls: Mutex<Vec<Ip>>,
    delay: bool,
    missing: bool,
}
impl Client for FakePorts {
    fn valid(&self, _: &Adapter) -> bool {
        !self.missing
    }
    fn check(&self, ad: &Adapter, i: Ip, p: u16, _slow: bool) -> Check {
        assert!(ad.range().unwrap().has(i));
        assert_ne!(i, BASE + 8);
        self.requests.lock().unwrap().push((i, p));
        if self.delay {
            thread::sleep(Duration::from_millis(20))
        }
        match (i - BASE, p) {
            (1, 80 | 443) | (4, 80) | (15, 1433 | 5432) => Check::Open,
            (_, 1521) => Check::Timeout,
            _ => Check::Rejected,
        }
    }
    fn inventory(&self, _ad: &Adapter, i: Ip, _: &Cancel) -> Inventory {
        self.inventory_calls.lock().unwrap().push(i);
        parse_remote(
            "RUSTYIPSCANNER1\r\nU|53|0.0.0.0|702\r\nT|443|192.168.2.1|400\r\nOK\r\n",
            i,
        )
    }
}
fn automatic(profile: Profile) -> (App, Arc<FakePorts>) {
    let (mut a, _) = start(Mode::Mixed);
    let client = Arc::new(FakePorts::default());
    a.client = Some(client.clone());
    a.ui.profile = profile;
    drain(&mut a);
    (a, client)
}
#[test]
fn profiles_are_unique_and_bounded() {
    for p in Profile::SET {
        let set = p
            .targets()
            .iter()
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(set.len(), p.targets().len());
        assert!(p
            .targets()
            .iter()
            .all(|n| Profile::Both.targets().contains(n)));
    }
    assert_eq!(Profile::Off.targets().len(), 0);
    assert_eq!(Profile::Web.targets(), [443, 80]);
    assert_eq!(
        Profile::Both.targets().len(),
        Profile::Standard.targets().len() + Profile::Database.targets().len()
    );
}
#[test]
fn automatic_only_known_active_hosts() {
    for p in Profile::SET {
        let (a, c) = automatic(p);
        let req = c.requests.lock().unwrap();
        assert_eq!(req.len(), 3 * p.targets().len());
        assert_eq!(a.ui.service_done, req.len());
        assert!(c.inventory_calls.lock().unwrap().is_empty());
        assert_eq!(
            req.iter().collect::<std::collections::BTreeSet<_>>().len(),
            req.len()
        );
        assert!(req
            .iter()
            .all(|(i, port)| [BASE + 1, BASE + 4, BASE + 15].contains(i)
                && p.targets().contains(port)));
        assert!(a.web_ready.is_none());
    }
}
#[test]
fn https_http_and_no_untrusted_strings() {
    let (a, _) = automatic(Profile::Both);
    let mut dev = a.ui.view.devices[&(BASE + 1)].clone();
    dev.name = "bad.invalid/\\\"?cmd".into();
    assert_eq!(
        dev.report.url(dev.addr, None).as_deref(),
        Some("https://192.168.2.1/")
    );
    assert_eq!(
        dev.report.url(dev.addr, Some(80)).as_deref(),
        Some("http://192.168.2.1/")
    );
    assert_eq!(dev.report.url(0x08080808, None), None);
    assert_eq!(dev.report.url(dev.addr, Some(445)), None);
    assert_eq!(
        a.ui.view.devices[&(BASE + 4)]
            .report
            .url(BASE + 4, None)
            .as_deref(),
        Some("http://192.168.2.4/")
    );
    assert!(a.ui.view.devices[&(BASE + 15)]
        .report
        .url(BASE + 15, None)
        .is_none());
}
#[test]
fn on_demand_web_preserves_database_report() {
    let (mut a, c) = automatic(Profile::Database);
    let i = BASE + 15;
    let before = c.requests.lock().unwrap().len();
    a.begin_services(Task::Single(i), Profile::Web, true);
    drain(&mut a);
    assert_eq!(c.requests.lock().unwrap().len(), before + 2);
    assert_eq!(a.ui.view.devices[&i].report.open(), [1433, 5432]);
    assert!(a.web_ready.is_none());
    assert_eq!(a.ui.detail.as_ref().unwrap().ip, i);
    let i = BASE + 1;
    a.begin_services(Task::Single(i), Profile::Web, true);
    drain(&mut a);
    assert_eq!(a.web_ready, Some(i));
}
#[test]
fn filter_sort_and_csv_port_columns() {
    let (mut a, _) = automatic(Profile::Both);
    a.search("port:1433".into());
    assert_eq!(a.ui.view.visible(), [BASE + 15]);
    a.search("PostgreSQL".into());
    assert_eq!(a.ui.view.visible(), [BASE + 15]);
    a.search("port:1521".into());
    assert!(a.ui.view.visible().is_empty());
    a.search("web".into());
    assert_eq!(a.ui.view.visible(), [BASE + 1, BASE + 4]);
    a.sort(Column::Ports);
    assert_eq!(a.ui.view.visible()[0], BASE + 1);
    a.sort(Column::Ports);
    assert_eq!(a.ui.view.visible()[0], BASE + 4);
    let data = a.csv_data().unwrap();
    assert_eq!(data.lines().count(), 3);
    assert!(data.contains("80, 443"));
    assert!(data.contains("1521 Zeitlimit"));
    a.ui.detail = Some(Detail::profile(BASE + 4));
    let data = a.csv_data().unwrap();
    assert_eq!(data.lines().count(), 13);
    assert!(data.contains("192.168.2.4;TCP;80;HTTP;Standard + DB;Erreichbar"));
}
#[test]
fn manual_targets_must_be_current_and_active() {
    let (mut a, c) = automatic(Profile::Off);
    for i in [BASE + 8, BASE + 255, BASE + 9999, 0x08080808] {
        a.begin_services(Task::Single(i), Profile::Both, false);
        a.begin_services(Task::Listeners(i), Profile::Off, false);
        assert!(!a.ui.busy())
    }
    assert!(c.requests.lock().unwrap().is_empty());
    assert!(c.inventory_calls.lock().unwrap().is_empty());
    a.begin_services(Task::Single(BASE + 4), Profile::Standard, false);
    drain(&mut a);
    assert_eq!(c.requests.lock().unwrap().len(), 7);
    assert!(c.requests.lock().unwrap().iter().all(|x| x.0 == BASE + 4));
    assert_eq!(a.ui.profile, Profile::Off);
}
#[test]
fn cancelled_profile_never_opens_browser() {
    let (mut a, _) = automatic(Profile::Off);
    a.client = Some(Arc::new(FakePorts {
        delay: true,
        ..Default::default()
    }));
    a.begin_services(Task::Single(BASE + 1), Profile::Web, true);
    a.stop_scan();
    drain(&mut a);
    assert!(a.web_ready.is_none() && !a.ui.busy());
    assert!(a.ui.view.devices[&(BASE + 1)]
        .report
        .results
        .iter()
        .all(|x| x.1 == Check::Cancelled))
}
#[test]
fn changed_adapter_cancels_port_job() {
    let (mut a, _) = automatic(Profile::Off);
    let c = Arc::new(FakePorts {
        missing: true,
        ..Default::default()
    });
    a.client = Some(c.clone());
    a.begin_services(Task::Single(BASE + 1), Profile::Web, true);
    drain(&mut a);
    assert!(a.web_ready.is_none());
    assert!(c.requests.lock().unwrap().is_empty());
    assert!(a.ui.note.contains("Adapter"));
}
#[test]
fn inventory_is_manual_and_separate_from_connections() {
    let (mut a, c) = automatic(Profile::Off);
    a.begin_services(Task::Listeners(BASE + 1), Profile::Off, false);
    drain(&mut a);
    assert!(c.requests.lock().unwrap().is_empty());
    assert_eq!(*c.inventory_calls.lock().unwrap(), [BASE + 1]);
    let csv = a.csv_data().unwrap();
    assert!(csv.contains("192.168.2.1;TCP;443;HTTPS;192.168.2.1;400;Lauschend"));
    assert!(csv.contains("192.168.2.1;UDP;53;DNS;0.0.0.0;702;Gebunden"));
    assert!(!a.ui.view.devices[&(BASE + 1)].report.has(443));
    assert!(a.web_ready.is_none());
}
#[test]
fn inventory_rejects_bad_rows() {
    for text in [
        "",
        "RUSTYIPSCANNER1\nT|443|0.0.0.0|4\n",
        "RUSTYIPSCANNER1\nT|65536|0.0.0.0|1\nOK",
        "RUSTYIPSCANNER1\nT|0|0.0.0.0|1\nOK",
        "RUSTYIPSCANNER1\nU|53|10.9.4.2|6\nOK",
        "RUSTYIPSCANNER1\nT|443|0.0.0.0|=A1\nOK",
        "RUSTYIPSCANNER1\nK|90|0.0.0.0|1\nOK",
    ] {
        assert!(parse_remote(text, BASE + 1).is_err());
    }
    let rows = parse_remote(
        "RUSTYIPSCANNER1\nT|65535|0.0.0.0|42\nT|65535|0.0.0.0|42\nOK",
        BASE + 1,
    )
    .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].port, 65535);
}
#[test]
fn native_tables_bindings_and_byte_order() {
    let i = BASE + 1;
    let s = &[
        4,
        2,
        i.to_be(),
        443u16.to_be() as u32,
        0,
        0,
        8181,
        2,
        0,
        5432u16.to_be() as u32,
        0,
        0,
        18,
        2,
        0x7f000001u32.to_be(),
        80u16.to_be() as u32,
        0,
        0,
        25,
        5,
        0,
        80u16.to_be() as u32,
        1,
        1,
        888,
    ];
    let tcp = decode_local(s, 6, false, i).unwrap();
    assert_eq!(
        tcp,
        [
            Listener {
                port: 443,
                udp: false,
                any: false,
                pid: 8181
            },
            Listener {
                port: 5432,
                udp: false,
                any: true,
                pid: 18
            }
        ]
    );
    let u = &[
        2,
        0,
        53u16.to_be() as u32,
        1,
        (BASE + 2).to_be(),
        53u16.to_be() as u32,
        9,
    ];
    assert_eq!(
        decode_local(u, 3, true, i).unwrap(),
        [Listener {
            port: 53,
            udp: true,
            any: true,
            pid: 1
        }]
    );
    assert!(decode_local(&s[..10], 6, false, i).is_err());
    assert!(decode_local(&[], 3, true, i).is_err());
}
#[test]
fn inventory_rejects_trailing_overlong_or_ambiguous_records() {
    for s in [
        "RUSTYIPSCANNER1\nOK\nT|80|0.0.0.0|2",
        "RUSTYIPSCANNER1\nOK\nOK",
        "RUSTYIPSCANNER1\nT|+80|0.0.0.0|2\nOK",
        "RUSTYIPSCANNER1\nT|80|0.0.0.0|+9\nOK",
    ] {
        assert!(parse_remote(s, BASE + 1).is_err());
    }
    assert!(parse_remote(&"X".repeat(MAX_INVENTORY_BYTES + 1), BASE + 1).is_err());
}
#[test]
fn web_followup_is_labeled_in_both_csv_formats() {
    let (mut a, _) = automatic(Profile::Database);
    let i = BASE + 15;
    a.begin_services(Task::Single(i), Profile::Web, true);
    drain(&mut a);
    assert!(a.csv_data().unwrap().contains("Datenbanken + Web"));
    assert!(a.ui.view.csv().contains("Datenbanken + Web"));
}

#[test]
fn language_change_preserves_search_selection_and_csv_schema() {
    use crate::{export::clipboard_row, i18n::set_english};
    let (mut a, c) = automatic(Profile::Both);
    let id = BASE + 1;
    let n = c.requests.lock().unwrap().len();
    let d = a.ui.view.devices.get_mut(&id).unwrap();
    // A real name may itself match a program label.
    d.name = "Dieser PC".into();
    d.fresh = true;
    d.mac = Some([0x02, 0x11, 0x22, 0x33, 0x44, 0x55]);
    a.sort(Column::Vendor);
    a.search("neu lokal port:443".into());
    a.select(id);
    let de = a.csv_data().unwrap();
    assert!(de.starts_with("\u{feff}IP-Adresse;Gerätename;MAC-Adresse"));
    assert!(de.contains("\"Lokal vergeben\""));
    assert!(de.contains("\"Ja\";\"Ja\""));
    for english in [true, false, true] {
        a.switch_language(|| {
            set_english(english);
            true
        });
        assert_eq!(a.ui.view.visible(), [id]);
        assert_eq!(a.ui.view.selected, Some(id));
        assert_eq!(a.ui.view.sort, Column::Vendor);
        let csv = a.csv_data().unwrap();
        assert_eq!(csv.lines().count(), 2);
        for row in csv.lines() {
            assert_eq!(row.split(';').count(), 11);
        }
        let d = &a.ui.view.devices[&id];
        let copied = clipboard_row(d);
        assert!(csv.contains("\"Dieser PC\""));
        assert_eq!(copied.split('\t').nth(1), Some("Dieser PC"));
        assert_eq!(d.label(), "Dieser PC");
        assert_eq!(d.report.open(), [80, 443]);
        if english {
            assert!(csv.starts_with("\u{feff}IP address;Device name;MAC address"));
            assert!(csv.contains("\"Locally assigned\""));
            assert!(csv.contains("\"Yes\";\"Yes\""));
            assert!(copied.contains("1521 Timeout"));
            assert!(copied.contains("443 Reachable"));
        } else {
            assert_eq!(csv, de);
        }
    }
    a.search("new locally assigned port:443".into());
    set_english(false);
    assert_eq!(a.ui.view.visible(), [id]);
    assert_eq!(n, c.requests.lock().unwrap().len());
}

#[test]
fn detail_and_listener_exports_follow_language_without_changing_the_data() {
    use crate::i18n::set_english;
    let (mut a, c) = automatic(Profile::Database);
    let ip = BASE + 1;
    a.begin_services(Task::Single(ip), Profile::Web, true);
    drain(&mut a);
    a.ui.detail = Some(Detail::profile(ip));
    let de = a.csv_data().unwrap();
    assert!(de.contains("443;HTTPS;Datenbanken + Web;Erreichbar"));
    set_english(true);
    let en = a.csv_data().unwrap();
    assert!(
        en.starts_with("\u{feff}IP address;Protocol;Port;Typical service;Profile;Connection\r\n")
    );
    assert!(en.contains("443;HTTPS;Databases + Web;Reachable"));
    assert!(en.contains("1521;Oracle Net;Databases + Web;Timeout"));
    assert_eq!(de.lines().count(), en.lines().count());
    a.begin_services(Task::Listeners(ip), Profile::Off, false);
    drain(&mut a);
    let rows = a.csv_data().unwrap();
    assert!(
        rows.starts_with("\u{feff}IP address;Protocol;Port;Typical service;Binding;PID;Status\r\n")
    );
    assert!(rows.contains("192.168.2.1;TCP;443;HTTPS;192.168.2.1;400;Listening"));
    assert!(rows.contains("192.168.2.1;UDP;53;DNS;0.0.0.0;702;Bound"));
    set_english(false);
    assert!(a.csv_data().unwrap().contains(";400;Lauschend"));
    assert_eq!(c.inventory_calls.lock().unwrap().len(), 1);
}

#[test]
fn bilingual_mac_details_keep_the_registered_owner_and_prefix() {
    use crate::{i18n::set_english, registry::details};
    let mac = Some([0x00, 0x55, 0xda, 0x30, 0x12, 0xff]);
    let owner = vendor(mac);
    let de = details(mac);
    assert!(de.contains("Registriert für"));
    set_english(true);
    let en = details(mac);
    assert!(en.contains("Registered to"));
    assert_eq!(vendor(mac), owner);
    for value in [de, en] {
        assert!(value.contains("Novexx Solutions GmbH"));
        assert!(value.contains("00:55:DA:30:00:00/28"));
    }
    assert_eq!(
        vendor(Some([0, 0x55, 0xda, 0xf0, 0, 0])),
        "Private registration"
    );
    assert_eq!(vendor(Some([0, 1, 0xc8, 0, 0, 1])), "Multiple matches");
    assert!(details(None).contains("No MAC address"));
    assert!(details(Some([2; 6])).contains("Locally assigned"));
}

#[test]
fn language_change_keeps_selected_device_on_screen_when_sort_order_changes() {
    use crate::i18n::set_english;
    let mut a = App::new(|_| String::new());
    a.resize_view(850, 510);
    let id = BASE + 1;
    a.ui.view
        .devices
        .insert(id, Device::new(id, State::Local, None, false));
    for n in 2..40 {
        let mut dev = Device::new(BASE + n, State::Ping, None, false);
        dev.name = format!("Host-{n}");
        a.ui.view.devices.insert(dev.addr, dev);
    }
    a.sort(Column::Name);
    a.select(id);
    assert_eq!(a.ui.view.visible()[0], id);
    a.switch_language(|| {
        set_english(true);
        false
    });
    let pos = a.ui.view.visible().iter().position(|i| *i == id).unwrap();
    assert_eq!(pos, 38);
    assert!((a.ui.view.offset..a.ui.view.offset + a.layout().capacity()).contains(&pos));
    assert_eq!(a.ui.view.selected, Some(id));
    assert!(a.ui.note.contains("session"));
    a.switch_language(|| {
        set_english(false);
        true
    });
    assert_eq!(a.ui.view.offset, 0);
    assert!(a.ui.note.is_empty());
}

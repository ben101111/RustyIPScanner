use crate::i18n::{is_english, set_english, tr};
use crate::services::*;
// Test fixture only. No sample addresses or simulated results are compiled into the app.
use crate::{model::*, ui::*};
use std::fmt::Write;
fn fixture() -> Ui {
    let mut s = Ui::default();
    let base = 0xc0a80a00;
    s.adapter = Some(Adapter {
        index: 4,
        addr: base + 28,
        name: "Ethernet".into(),
        prefix: 24,
        gateway: Some(base + 1),
        mac: None,
        wifi: false,
        metric: 1,
    });
    s.phase = Phase::Finished;
    s.profile = Profile::Both;
    s.checked.fill(true);
    s.done = 254;
    s.seconds = 2.57;
    s.has_previous = true;
    s.when = "14:36:08".into();
    use State::*;
    for (i, label, id, state, ms) in [
        (1, "fritz.box", 0xBC0543, Ping, 1),
        (3, "switch-01", 0xF09FC2, Ping, 0),
        (6, tr("NAS-Buero", "NAS-Office"), 0x9009D0, Ping, 1),
        (9, tr("PRN-Empfang", "PRN-Reception"), 0x008077, Arp, 0),
        (12, tr("AP-Flur", "AP-Hall"), 0xF09FC2, Ping, 2),
        (15, tr("NB-Vertrieb", "NB-Sales"), 0xD0431E, Cache, 0),
        (20, tr("IP-Telefon-01", "IP-Phone-01"), 0x44DBD2, Ping, 2),
        (28, tr("TECHNIK-01", "TECH-01"), 0xE4C767, Local, 0),
        (32, "Surface", 0x70F8AE, Ping, 4),
        (35, "iPad", 0xF0EE7A, Cache, 0),
        (36, "", 0x641B2F, Arp, 0),
        (42, "PC-42", 0x644ED7, Ping, 0),
        (44, "", 0xF0EE7A, Arp, 0),
        (56, tr("PC-Buero", "PC-Office"), 0xD0431E, Ping, 1),
        (62, "", 0xE4C767, Ping, 1),
        (72, "", 0x44DBD2, Ping, 2),
        (77, "AP-West", 0xF09FC2, Ping, 1),
        (81, "", 0xF0EE7A, Cache, 0),
        (105, "", 0xD0431E, Ping, 2),
        (117, "", 0xD0431E, Cache, 0),
        (136, "", 0xF0EE7A, Arp, 0),
        (144, "", 0xD0431E, Ping, 1),
        (165, "", 0xD0431E, Ping, 2),
        (192, "", 0xF0EE7A, Arp, 0),
        (207, "", 0xD0431E, Ping, 7),
        (212, "", 0xF0EE7A, Ping, 3),
        (225, "", 0xD0431E, Ping, 8),
        (253, "", 0xD0431E, Cache, 0),
    ] {
        let id: u32 = id;
        let b = id.to_be_bytes();
        let mut d = Device::new(
            base + i,
            state,
            Some([
                b[1],
                b[2],
                b[3],
                (i * 67) as u8,
                (i * 39 + 55) as u8,
                (i * 13 + 2) as u8,
            ]),
            i == 1,
        );
        d.name = label.into();
        d.fresh = i == 12 || i == 42;
        d.ms = (state == Ping).then_some(ms);
        if state != Cache {
            d.report = Report::init(Profile::Both);
            let open: &[u16] = match i {
                1 => &[80, 443],
                3 => &[443],
                6 => &[22, 80, 443, 445, 5432],
                9 => &[80, 631, 9100],
                12 => &[443],
                20 => &[80, 443],
                28 => &[1433, 3389],
                42 | 56 => &[445],
                72 | 77 => &[443],
                _ => &[],
            };
            for (port, c) in &mut d.report.results {
                *c = if open.contains(port) {
                    Check::Open
                } else if *port == 1521 && matches!(i, 36 | 77 | 105 | 225) {
                    Check::Timeout
                } else {
                    Check::Rejected
                }
            }
        }
        s.view.devices.insert(d.addr, d);
    }
    s
}
#[test]
fn layout_sizes_and_actions() {
    let mut u = fixture();
    for (w, h) in [
        (850, 510),
        (930, 600),
        (1000, 720),
        (1120, 766),
        (1600, 960),
    ] {
        for p in [16, 24, 25, 26, 27, 28, 29, 30] {
            let a = u.adapter.as_mut().unwrap();
            a.prefix = p;
            a.addr = 0xc0a80a1d;
            let r = a.range().unwrap();
            let f = u.build(w, h);
            assert_eq!(
                f.areas
                    .iter()
                    .filter(|(_, a)| matches!(a, Action::Cell(_)))
                    .count(),
                r.len()
            );
            for (rect, action) in &f.areas {
                let Rect(x, y, rw, rh) = *rect;
                assert!(
                    x >= 0 && y >= 0 && x + rw <= w && y + rh <= h,
                    "{rect:?} {w} {h} {action:?}"
                );
                assert_eq!(
                    f.at(x + rw / 2, y + rh / 2),
                    *action,
                    "at {x} {y} in {w} {h}"
                )
            }
        }
    }
}
#[test]
fn draw_preview() {
    let Ok(out) = std::env::var("RUSTYIPSCANNER_PREVIEW") else {
        return;
    };
    for english in [false, true] {
        set_english(english);
        draw_previews(&out);
    }
    set_english(false);
}

fn draw_previews(out: &str) {
    let suffix = if is_english() { "-en" } else { "" };
    for (w, h) in [
        (1120, 766),
        (850, 545),
        (1000, 680),
        (1001, 684),
        (1916, 997),
        (1366, 706),
        (1280, 720),
        (1259, 665),
        (1920, 995),
        (1024, 654),
        (1260, 650),
        (1121, 796),
        (1122, 766),
    ] {
        let mut s = fixture();
        if w >= 1260 {
            s.view.selected = Some(0xc0a80a06);
            s.adapter.as_mut().unwrap().name =
                tr("vEthernet (Testnetz)", "vEthernet (Test network)").into();
        }
        if w == 1920 {
            s.view.selected = None;
            s.phase = Phase::Ready;
            s.checked.fill(false);
            s.done = 0;
            s.profile = Profile::Web;
            for d in s.view.devices.values_mut() {
                d.report = Report::default();
                if d.state != State::Local {
                    d.state = State::Cache;
                    d.name.clear();
                    d.fresh = false;
                    d.ms = None;
                }
            }
        }
        if w == 1000 {
            s = Ui::default()
        }
        if w == 1121 || w == 1122 {
            let mut detail = Detail::profile(0xc0a80a06);
            if w == 1122 {
                detail.page = Page::Table(
                    [80, 443, 445, 5432]
                        .iter()
                        .map(|&port| Listener {
                            udp: false,
                            port,
                            any: true,
                            pid: 1280,
                        })
                        .collect(),
                );
            }
            s.detail = Some(detail);
        }
        let mut f = s.build(w, h);
        for shape in &mut f.shapes {
            if let Draw::Text(_, text, _, _, _, _) = shape {
                if text.starts_with(tr("254 geprüft", "254 checked")) {
                    *text = tr("254 Adressen", "254 addresses").into()
                }
                if text.starts_with(tr("Scan um", "Scan at")) {
                    *text = tr(
                        "Beispieldaten   ·   Rechtsklick für Aktionen",
                        "Sample data   ·   Right-click for actions",
                    )
                    .into()
                }
                if text.starts_with(tr("Bereit", "Ready")) && w == 1920 {
                    *text = tr("Beispieldaten   ·   Bereit", "Sample data   ·   Ready").into()
                }
                if s.detail.is_some() && text == tr("Portübersicht", "Port overview") {
                    *text = tr("Portübersicht · Beispiel", "Port overview · Example").into();
                }
            }
        }
        if s.detail.is_none() {
            let r = s.layout(w, h).search();
            f.shapes.push(Draw::Text(
                Rect(r.0 + 35, r.1, r.2 - 52, 36),
                tr("IP, Name, MAC, Port", "IP, name, MAC, port").into(),
                14,
                400,
                0x748791,
                Align::Left,
            ));
        }
        let mut svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"##
        );
        for draw in f.shapes {
            match draw{
         Draw::Box(Rect(x,y,w,h),r,c)=>writeln!(svg,r##"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="#{c:06x}"/>"##).unwrap(),
         Draw::Line(x,y,a,b,size,c)=>writeln!(svg,r##"<line x1="{x}" y1="{y}" x2="{a}" y2="{b}" stroke-width="{size}" stroke-linecap="round" stroke="#{c:06x}"/>"##).unwrap(),
         Draw::Text(Rect(x,y,w,h),s,size,weight,c,align)=>{
           let (x,anchor)=match align{Align::Left=>(x,"start"),Align::Center=>(x+w/2,"middle"),Align::Right=>(x+w,"end")};
           let y=y+h/2+((size as f32)*0.35).round() as i32;
           let s=s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;");
           writeln!(svg,r##"<text x="{x}" y="{y}" font-family="Inter" font-size="{size}" font-weight="{weight}" text-anchor="{anchor}" fill="#{c:06x}">{s}</text>"##).unwrap()
         }
        }
        }
        svg.push_str("</svg>");
        std::fs::write(format!("{out}/{w}{suffix}.svg"), svg).unwrap();
    }
}
#[test]
fn detail_layout_and_controls() {
    let mut u = fixture();
    for (w, h) in [
        (850, 510),
        (930, 600),
        (1000, 720),
        (1120, 766),
        (1600, 960),
    ] {
        let i = 0xc0a80a06;
        let main = u.build(w, h);
        assert!(main.areas.iter().any(|x| x.1 == Action::Profile));
        if u.layout(w, h).capacity() >= 3 && w < 1260 {
            assert!(main.areas.iter().any(|x| x.1 == Action::More(i)))
        }
        for page in [
            Page::Profile,
            Page::Loading,
            Page::Error("Nicht verfügbar."),
            Page::Table(vec![Listener::default(); 100]),
        ] {
            u.detail = Some(Detail {
                ip: i,
                page,
                offset: 0,
            });
            let f = u.build(w, h);
            assert!(f.areas.iter().any(|x| x.1 == Action::Return));
            assert!(f.areas.iter().any(|x| x.1 == Action::Web));
            assert!(!f.areas.iter().any(|x| x.1 == Action::Search));
            for (rect, action) in &f.areas {
                let Rect(x, y, rw, rh) = *rect;
                assert!(x >= 0 && y >= 0 && x + rw <= w && y + rh <= h);
                assert_eq!(f.at(x + rw / 2, y + rh / 2), *action)
            }
        }
        u.detail = None;
    }
}

#[test]
fn full_hd_compact_and_comfortable_row_counts() {
    let mut u = fixture();
    for i in 0xc0a80a55..0xc0a80a67 {
        u.view
            .devices
            .insert(i, Device::new(i, State::Cache, None, false));
    }
    assert_eq!(u.view.devices.len(), 46);
    for (compact, count) in [(true, 23), (false, 17)] {
        u.compact = compact;
        let l = u.layout(1916, 997);
        let f = u.build(1916, 997);
        assert!(l.sidebar.is_some());
        assert_eq!(l.capacity(), count);
        let rows: Vec<_> = f
            .areas
            .iter()
            .filter(|(_, a)| matches!(a, Action::Row(_)))
            .collect();
        assert_eq!(rows.len(), count);
        let mut next = l.start();
        for (r, _) in rows {
            assert_eq!(r.1, next);
            assert!(r.3 >= l.row);
            next += r.3;
        }
        assert_eq!(next, l.foot());
        assert!(f
            .shapes
            .iter()
            .any(|d| matches!(d,Draw::Text(_,s,_,_,_,_) if s==&format!("1–{count} von 46"))));
    }
}

#[test]
fn dashboard_controls_across_breakpoints() {
    let mut u = fixture();
    let ip = 0xc0a80a06;
    u.view.selected = Some(ip);
    for (w, h) in [
        (850, 510),
        (930, 600),
        (991, 710),
        (999, 699),
        (1000, 600),
        (1120, 766),
        (1259, 650),
        (1260, 649),
        (1260, 650),
        (1280, 720),
        (1366, 706),
        (1400, 753),
        (1540, 841),
        (1540, 842),
        (1916, 997),
        (2560, 1380),
    ] {
        for (map, compact) in [(true, true), (false, true), (true, false), (false, false)] {
            u.compact = compact;
            u.map = map;
            let f = u.build(w, h);
            let l = u.layout(w, h);
            let side = map && w >= 1260 && h >= 650;
            assert_eq!(l.sidebar.is_some(), side);
            assert_eq!(l.strip, map && !side);
            assert_eq!(
                f.areas
                    .iter()
                    .filter(|(_, a)| matches!(a, Action::Cell(_)))
                    .count(),
                if map { 254 } else { 0 }
            );
            for a in [
                Action::Density,
                Action::ToggleMap,
                Action::Search,
                Action::Scan,
                Action::Adapter,
                Action::Profile,
                Action::Export,
            ] {
                assert_eq!(f.areas.iter().filter(|x| x.1 == a).count(), 1);
            }
            assert_eq!(
                f.areas.iter().find(|x| x.1 == Action::Search).unwrap().0,
                l.search()
            );
            assert_eq!(f.areas.iter().any(|x| x.1 == Action::OpenFor(ip)), side);
            if let Some(r) = l.sidebar {
                assert!(r.0 > l.table.0 + l.table.2);
                assert!(f
                    .areas
                    .iter()
                    .any(|(b, a)| *a == Action::More(ip) && b.0 >= r.0));
            }
            for (r, a) in &f.areas {
                let Rect(x, y, rw, rh) = *r;
                assert!(
                    x >= 0 && y >= 0 && rw > 0 && rh > 0 && x + rw <= w && y + rh <= h,
                    "{a:?} {r:?} in {w} {h}"
                );
                assert_eq!(f.at(x + rw / 2, y + rh / 2), *a, "{a:?} {r:?} in {w} {h}");
                if matches!(a, Action::Row(_)) {
                    assert!(y >= l.start() && y + rh <= l.foot())
                }
            }
            for shape in &f.shapes {
                if let Draw::Text(Rect(x, y, rw, rh), s, _, _, _, _) = shape {
                    assert!(
                        *x >= 0 && *y >= 0 && *rw > 0 && *rh > 0 && x + rw <= w && y + rh <= h,
                        "{s} in {w} {h}"
                    );
                }
            }
        }
    }
}
#[test]
fn dashboard_cache_is_not_a_zero_port_result() {
    let mut u = fixture();
    let ip = 0xc0a80a0f;
    u.view.selected = Some(ip);
    let f = u.build(1916, 997);
    assert!(!f.areas.iter().any(|(_, a)| matches!(a, Action::OpenFor(_))));
    assert!(f
        .shapes
        .iter()
        .any(|d| matches!(d,Draw::Text(_,s,_,_,_,_) if s.contains("Ports ungeprüft"))));
    assert!(!f
        .shapes
        .iter()
        .any(|d| matches!(d,Draw::Text(Rect(x,_,_,_),s,_,_,_,_) if *x>1492&&s=="0")));
}

#[test]
fn brand_and_adapter_fit_the_minimum_and_breakpoint_widths() {
    let ui = fixture();
    for w in [
        850, 866, 923, 999, 1000, 1001, 1044, 1045, 1260, 1366, 1916, 2560,
    ] {
        let f = ui.build(w, 720);
        let l = ui.layout(w, 720);
        let adapter = l.adapter();
        let brand = f
            .shapes
            .iter()
            .find_map(|draw| match draw {
                Draw::Text(rect, s, size, _, _, _) if s == "RustyIPScanner" => Some((*rect, *size)),
                _ => None,
            })
            .expect("brand in toolbar");
        let (r, size) = brand;
        assert!(
            r.2 >= size * 8 && r.0 + r.2 + 14 <= adapter.0,
            "brand {r:?} at {w}"
        );
        assert!(adapter.0 + adapter.2 + 10 <= l.profile().0);
        let cidr = ui.adapter.as_ref().unwrap().range().unwrap().cidr();
        assert!(f.shapes.iter().any(|d|matches!(d,Draw::Text(Rect(x,y,rw,_),s,_,_,_,_)
            if *y < 60 && s == &cidr && *rw>=126 && *x>=adapter.0 && *x+*rw+26<=adapter.0+adapter.2)),"CIDR at {w}");
    }
}

#[test]
fn sidebar_and_port_detail_distinguish_unknown_from_rejected() {
    use Check::*;
    let mut ui = fixture();
    let ip = 0xc0a80a06;
    ui.view.selected = Some(ip);
    for (checks, expected) in [
        (vec![], "Ungeprüft"),
        (vec![Pending, Rejected], "Prüfung läuft"),
        (vec![Rejected, Timeout], "Unklar"),
        (vec![Error, Rejected], "Unklar"),
        (vec![Cancelled, Timeout], "Abgebrochen"),
        (vec![Rejected, Rejected], "0 erreichbar"),
        (vec![Open, Error], "1 bestätigt"),
        (vec![Open, Rejected], "1 erreichbar"),
    ] {
        let mut report = Report::default();
        if !checks.is_empty() {
            report = Report::init(Profile::Web);
            for ((_, check), value) in report.results.iter_mut().zip(checks) {
                *check = value
            }
        }
        ui.view.devices.get_mut(&ip).unwrap().report = report;
        for (w, h) in [(1260, 650), (1916, 997)] {
            let panel = ui.layout(w, h).sidebar.unwrap();
            for detail in [false, true] {
                ui.detail = detail.then(|| Detail::profile(ip));
                let frame = ui.build(w, h);
                let labels: Vec<_> = frame
                    .shapes
                    .iter()
                    .filter_map(|s| match s {
                        Draw::Text(Rect(x, _, _, _), text, _, _, _, _)
                            if detail || *x >= panel.0 =>
                        {
                            Some(text.as_str())
                        }
                        _ => None,
                    })
                    .collect();
                assert!(labels.contains(&expected), "{expected} at {w}: {labels:?}");
                assert_eq!(labels.contains(&"0 erreichbar"), expected == "0 erreichbar");
            }
        }
    }
}

#[test]
fn empty_cache_entry_is_unchecked_even_in_port_detail() {
    let mut ui = fixture();
    let ip = 0xc0a80a0f;
    ui.detail = Some(Detail::profile(ip));
    let frame = ui.build(850, 510);
    assert!(frame
        .shapes
        .iter()
        .any(|s| matches!(s,Draw::Text(_,t,_,_,_,_) if t=="Ungeprüft")));
    assert!(!frame
        .areas
        .iter()
        .any(|(_, a)| matches!(a, Action::Web | Action::Inventory | Action::DetailProfile)));
}

#[test]
fn preview_uses_the_same_visible_row_as_the_table() {
    let mut ui = fixture();
    ui.view.offset = 27;
    let (w, h) = (1916, 997);
    let sidebar = ui.layout(w, h).sidebar.unwrap();
    let f = ui.build(w, h);
    let first = f
        .areas
        .iter()
        .find_map(|(_, a)| match a {
            Action::Row(i) => Some(*i),
            _ => None,
        })
        .unwrap();
    assert!(f
        .areas
        .iter()
        .any(|(r, a)| r.0 >= sidebar.0 && *a == Action::Copy(first)));
}

#[test]
fn added_web_checks_are_visible_in_profile_labels() {
    let mut ui = fixture();
    let ip = 0xc0a80a06;
    let mut report = Report::init(Profile::Database);
    report
        .results
        .extend([(80, Check::Rejected), (443, Check::Open)]);
    ui.view.devices.get_mut(&ip).unwrap().report = report;
    ui.view.selected = Some(ip);
    for detail in [false, true] {
        ui.detail = detail.then(|| Detail::profile(ip));
        let f = ui.build(1260, 650);
        assert!(f
            .shapes
            .iter()
            .any(|d| matches!(d,Draw::Text(_,t,_,_,_,_) if t=="Datenbanken + Web")));
    }
}

fn has_label(f: &Frame, expected: &str) -> bool {
    f.shapes
        .iter()
        .any(|d| matches!(d, Draw::Text(_, text, _, _, _, _) if text == expected))
}

#[test]
fn language_control_and_labels_fit_both_pages() {
    for english in [false, true] {
        set_english(english);
        let mut ui = fixture();
        let ip = 0xc0a80a06;
        ui.view.selected = Some(ip);
        for (w, h) in [
            (850, 510),
            (930, 600),
            (999, 699),
            (1000, 600),
            (1120, 766),
            (1259, 650),
            (1260, 650),
            (1366, 706),
            (1916, 997),
            (2560, 1380),
        ] {
            for detail in [false, true] {
                ui.detail = detail.then(|| Detail::profile(ip));
                let l = ui.layout(w, h);
                let r = l.language();
                let f = ui.build(w, h);
                assert_eq!(
                    f.areas
                        .iter()
                        .filter(|(_, a)| *a == Action::Language)
                        .count(),
                    1
                );
                assert_eq!(f.at(r.0 + r.2 / 2, r.1 + r.3 / 2), Action::Language);
                assert!(r.0 >= 0 && r.1 >= 0 && r.0 + r.2 <= w && r.1 + r.3 <= h);
                let active = if english { "EN" } else { "DE" };
                assert!(f.shapes.iter().any(
                    |d| matches!(d,Draw::Text(q,text,_,700,_,_) if text == active && r.has(q.0,q.1))
                ));
                for shape in &f.shapes {
                    if let Draw::Text(q, text, _, _, _, _) = shape {
                        if q.1 < r.1 + r.3
                            && q.1 + q.3 > r.1
                            && !matches!(text.as_str(), "DE" | "EN" | "/")
                        {
                            assert!(
                                q.0 + q.2 <= r.0 || q.0 >= r.0 + r.2,
                                "language button overlaps {text} in {w}x{h}"
                            );
                        }
                    }
                }
                let expected = match (detail, english) {
                    (false, false) => ["Scan starten", "Kompakt", "Karte", "Aktiv"],
                    (false, true) => ["Start scan", "Compact", "Map", "Active"],
                    (true, false) => ["Portübersicht", "TCP-Prüfung", "Protokoll", "HTTPS öffnen"],
                    (true, true) => ["Port overview", "TCP checks", "Protocol", "Open HTTPS"],
                };
                for text in expected {
                    assert!(has_label(&f, text), "missing {text} in {w}x{h}");
                }
            }
        }
    }
    set_english(false);
}

#[test]
fn language_switch_updates_existing_results_warnings_and_errors() {
    set_english(false);
    let mut ui = fixture();
    let ip = 0xc0a80a06;
    ui.view.selected = Some(ip);
    ui.warning = Some(crate::i18n::Warning::Incomplete(1));
    let message = crate::i18n::messages::NETWORK_CHANGED;
    for english in [true, false, true] {
        set_english(english);
        ui.detail = None;
        ui.note.clear();
        let f = ui.build(1916, 997);
        assert!(
            has_label(&f, "NAS-Buero"),
            "actual host names remain unchanged"
        );
        assert!(has_label(&f, tr("1–23 von 28", "1–23 of 28")));
        assert!(has_label(
            &f,
            tr("254 geprüft   ·   2,57 s", "254 checked   ·   2.57 s")
        ));
        assert!(has_label(
            &f,
            tr(
                "Eine Adresse nicht prüfbar. Ergebnis unvollständig.",
                "One address could not be checked. Results are incomplete."
            )
        ));
        ui.note = message.to_string();
        assert!(has_label(
            &ui.build(1916, 997),
            &crate::i18n::message(message)
        ));
        ui.note.clear();
        ui.detail = Some(Detail {
            ip,
            page: Page::Error(message),
            offset: 0,
        });
        let f = ui.build(850, 510);
        assert!(has_label(
            &f,
            tr("Portliste nicht verfügbar", "Port list unavailable")
        ));
        assert!(has_label(&f, &crate::i18n::message(message)));
        assert_eq!(has_label(&f, message), !english);
        assert_eq!(ui.view.selected, Some(ip));
        assert_eq!(ui.view.devices[&ip].report.open().len(), 5);
    }
    set_english(false);
}

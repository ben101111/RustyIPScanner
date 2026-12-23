//! Shared logical geometry for paint, hit testing, native search field and scrolling.
use super::*;
const PAD: i32 = 14;
const TOP: i32 = 74;
const TABS: i32 = 52;
const HEADER: i32 = 34;
const FOOT: i32 = 37;
const CARD: i32 = 11;
const EDGE: Color = 0xd7e2e5;
const DIM: Color = 0x748891;
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub width: i32,
    pub height: i32,
    pub table: Rect,
    pub sidebar: Option<Rect>,
    pub strip: bool,
    pub row: i32,
    detail: bool,
}
impl Layout {
    pub fn start(self) -> i32 {
        self.table.1 + TABS + HEADER
    }
    pub fn foot(self) -> i32 {
        self.height - PAD - FOOT
    }
    pub fn capacity(self) -> usize {
        ((self.foot() - self.start()) / self.row).max(1) as usize
    }
    pub fn bar(self) -> Rect {
        Rect(
            self.table.0 + self.table.2 - 12,
            self.start() + 3,
            11,
            self.foot() - self.start() - 6,
        )
    }
    pub fn search(self) -> Rect {
        let t = self.table;
        let w = (t.2 - 584).clamp(218, 365);
        Rect(t.0 + t.2 - 204 - w, t.1 + 9, w, 34)
    }
    pub fn language(self) -> Rect {
        // The detail page spans the entire window, even if the device list has a sidebar.
        if self.detail {
            Rect(self.width - M - 382, self.height - BOTTOM + 6, 90, 28)
        } else {
            Rect(self.table.0 + self.table.2 - 320, self.foot() + 4, 90, 28)
        }
    }
    pub fn profile(self) -> Rect {
        let right = self.width - PAD;
        let x = if self.width < 1000 {
            right - 406
        } else {
            right - 554
        };
        Rect(x, 11, if self.width < 1000 { 142 } else { 182 }, 38)
    }
    pub fn adapter(self) -> Rect {
        let x = if self.width < 1000 { 226 } else { 255 };
        Rect(x, 7, (self.profile().0 - x - 12).min(454), 46)
    }
}
impl Ui {
    pub fn layout(&self, w: i32, h: i32) -> Layout {
        let side = self.map && w >= 1260 && h >= 650;
        let sw = (w * 22 / 100).clamp(334, 410);
        let strip = self.map && !side;
        let top = TOP + if strip { 108 } else { 0 };
        Layout {
            width: w,
            height: h,
            sidebar: side.then_some(Rect(w - PAD - sw, TOP, sw, h - TOP - PAD)),
            table: Rect(
                PAD,
                top,
                w - 2 * PAD - if side { sw + PAD } else { 0 },
                h - top - PAD,
            ),
            strip,
            row: if self.compact { 34 } else { 44 },
            detail: self
                .detail
                .as_ref()
                .is_some_and(|d| self.view.devices.contains_key(&d.ip)),
        }
    }
    pub fn build(&self, w: i32, h: i32) -> Frame {
        if let Some(detail) = &self.detail {
            if let Some(d) = self.view.devices.get(&detail.ip) {
                return self.details(w, h, detail, d);
            }
        }
        let l = self.layout(w, h);
        let mut f = Frame::default();
        let ids = self.view.visible();
        f.boxx(Rect(0, 0, w, h), 0, BG);
        self.toolbar(&mut f, l, !ids.is_empty());
        self.table(&mut f, l, &ids);
        if let Some(side) = l.sidebar {
            self.panel(&mut f, side, &ids, l.capacity())
        }
        if l.strip {
            self.small_map(&mut f, l)
        }
        f
    }
    fn button(
        &self,
        f: &mut Frame,
        r: Rect,
        act: Action,
        (icon, label): (&str, &str),
        selected: bool,
        enabled: bool,
    ) {
        let hot = self.hover == act && enabled;
        let bg = if hot {
            0xe4f3ef
        } else if selected {
            0xecf8f4
        } else {
            WHITE
        };
        let fg = if !enabled {
            0x94a7ae
        } else if selected || hot {
            TEAL
        } else {
            INK
        };
        f.outline(r, 8, if selected { 0xafdbcf } else { EDGE }, bg);
        let Rect(x, y, w, h) = r;
        let dx = if icon.is_empty() { 0 } else { 24 };
        if dx > 0 {
            f.icon(
                x + if label.is_empty() { w / 2 } else { 18 },
                y + h / 2,
                icon,
                fg,
                bg,
            )
        }
        if !label.is_empty() {
            f.txt(Rect(x + dx, y, w - dx - 2, h), label, 13, 600, fg, Center)
        }
        if enabled {
            f.hit(r, act)
        }
    }
    fn toolbar(&self, f: &mut Frame, l: Layout, can_export: bool) {
        let w = l.width;
        let narrow = w < 1000;
        let right = w - PAD;
        f.boxx(Rect(0, 0, w, 60), 0, WHITE);
        f.boxx(Rect(0, 59, w, 1), 0, SOFT);
        f.boxx(Rect(PAD + 3, 14, 32, 32), 9, DARK);
        for (x, y, c) in [
            (0, 0, MINT),
            (11, 0, 0x47b19d),
            (0, 11, 0x47b19d),
            (11, 11, MINT),
        ] {
            f.boxx(Rect(PAD + 10 + x, 21 + y, 7, 7), 2, c)
        }
        let ad = l.adapter();
        let brand_x = PAD + 45;
        f.txt(
            Rect(brand_x, 7, ad.0 - brand_x - 15, 46),
            "RustyIPScanner",
            if narrow { 18 } else { 22 },
            700,
            INK,
            Left,
        );
        f.boxx(Rect(ad.0 - 7, 14, 1, 32), 0, SOFT);
        let abg = if self.hover == Action::Adapter {
            0xeff6f5
        } else {
            WHITE
        };
        f.boxx(ad, 7, abg);
        // Preserve room for a full CIDR when the toolbar is at a breakpoint.
        let inset = if ad.2 < 210 {
            10
        } else {
            f.icon(ad.0 + 21, 30, "net", TEAL, abg);
            40
        };
        let primary = self
            .adapter
            .as_ref()
            .map(|a| a.name.as_str())
            .unwrap_or(tr("Adapter wählen", "Select adapter"));
        let secondary = self
            .adapter
            .as_ref()
            .and_then(|a| a.range())
            .map(|r| r.cidr())
            .unwrap_or(tr("Kein aktives Netz", "No active network").into());
        f.txt(
            Rect(ad.0 + inset, 9, ad.2 - inset - 28, 21),
            primary,
            14,
            600,
            INK,
            Left,
        );
        f.txt(
            Rect(ad.0 + inset, 29, ad.2 - inset - 28, 21),
            secondary,
            13,
            400,
            MUTED,
            Left,
        );
        f.icon(ad.0 + ad.2 - 15, 30, "down", MUTED, abg);
        if !self.busy() {
            f.hit(ad, Action::Adapter)
        }
        let p = l.profile();
        if p.0 - ad.0 - ad.2 > 204 {
            let tag = if self.busy() {
                self.progress()
            } else if let Some(a) = &self.adapter {
                crate::tf!("Eigene IP   {}", "Local IP   {}", ip(a.addr))
            } else {
                String::new()
            };
            f.txt(
                Rect(ad.0 + ad.2 + 20, 10, p.0 - ad.0 - ad.2 - 40, 40),
                tag,
                14,
                500,
                MUTED,
                Left,
            );
        }
        let bg = if self.hover == Action::Profile {
            0xf1f7f6
        } else {
            WHITE
        };
        f.outline(p, 8, EDGE, bg);
        if !narrow {
            f.txt(Rect(p.0 + 12, 11, 41, 38), "Ports", 13, 400, MUTED, Left)
        }
        let dx = if narrow { 11 } else { 53 };
        f.txt(
            Rect(p.0 + dx, 11, p.2 - dx - 25, 38),
            self.profile.name(),
            13,
            600,
            INK,
            Left,
        );
        f.icon(p.0 + p.2 - 15, 30, "down", MUTED, bg);
        if !self.busy() {
            f.hit(p, Action::Profile)
        }
        let scan = Rect(p.0 + p.2 + 9, 11, if narrow { 122 } else { 144 }, 38);
        let (a, t) = if self.adapter.is_none() {
            (Action::Adapter, tr("Neu laden", "Refresh"))
        } else if self.busy() {
            (Action::Scan, tr("Stoppen", "Stop"))
        } else {
            (Action::Scan, tr("Scan starten", "Start scan"))
        };
        let c = if self.busy() {
            0xb43b38
        } else if self.hover == a {
            0x006350
        } else {
            TEAL
        };
        f.boxx(scan, 8, c);
        f.icon(
            scan.0 + if narrow { 17 } else { 21 },
            30,
            if self.busy() { "stop" } else { "go" },
            WHITE,
            c,
        );
        f.txt(
            Rect(scan.0 + 24, 11, scan.2 - 28, 38),
            t,
            if narrow { 13 } else { 14 },
            600,
            WHITE,
            Center,
        );
        f.hit(scan, a);
        let ex = Rect(scan.0 + scan.2 + 9, 11, if narrow { 38 } else { 122 }, 38);
        self.button(
            f,
            ex,
            Action::Export,
            (
                "save",
                if narrow {
                    ""
                } else {
                    tr("CSV-Export", "Export CSV")
                },
            ),
            false,
            can_export,
        );
        for (act, x, icon) in [
            (Action::Options, right - 78, "settings"),
            (Action::Help, right - 37, "help"),
        ] {
            let rc = Rect(x, 11, 37, 38);
            let bg = if self.hover == act { BG } else { WHITE };
            f.boxx(rc, 8, bg);
            f.icon(x + 18, 30, icon, MUTED, bg);
            f.hit(rc, act);
        }
        if self.busy() {
            let (pos, total) = if self.task.is_some() {
                (self.service_done, self.service_total)
            } else {
                (
                    self.done,
                    self.adapter
                        .as_ref()
                        .and_then(|a| a.range())
                        .map_or(0, |r| r.len()),
                )
            };
            f.boxx(Rect(0, 57, w, 3), 0, 0xd4eae6);
            f.boxx(
                Rect(0, 57, w * pos as i32 / total.max(1) as i32, 3),
                0,
                0x1aba93,
            );
        }
    }
    fn progress(&self) -> String {
        if self.task.is_some() {
            return format!("TCP   {} / {}", self.service_done, self.service_total);
        }
        let total = self
            .adapter
            .as_ref()
            .and_then(|a| a.range())
            .map_or(0, |r| r.len());
        match self.phase {
            Phase::Ready => {
                if total > 0 {
                    crate::tf!("{} Adressen", "{} addresses", total)
                } else {
                    tr("Kein Netz", "No network").into()
                }
            }
            Phase::Stopping => tr("Stoppe …", "Stopping…").into(),
            Phase::Stopped => tr("Abgebrochen", "Cancelled").into(),
            Phase::Failed => tr("Fehler", "Error").into(),
            Phase::Scanning | Phase::Finished => {
                let progress = if self.phase == Phase::Scanning {
                    format!("{} / {}   ·   {:.1} s", self.done, total, self.seconds)
                } else {
                    crate::tf!(
                        "{} geprüft   ·   {:.2} s",
                        "{} checked   ·   {:.2} s",
                        self.done,
                        self.seconds
                    )
                };
                if is_english() {
                    progress
                } else {
                    progress.replace('.', ",")
                }
            }
        }
    }
    fn tabs(&self, f: &mut Frame, l: Layout) {
        let t = l.table;
        let y = t.1;
        let mut x = t.0 + 11;
        let n = self.view.devices.len();
        let c = self
            .view
            .devices
            .values()
            .filter(|d| d.state == State::Cache)
            .count();
        let new = self.view.devices.values().filter(|d| d.fresh).count();
        for (filter, label, count, w) in [
            (Filter::All, tr("Alle", "All"), n, 74),
            (Filter::Active, tr("Aktiv", "Active"), n - c, 91),
            (Filter::Cache, "Cache", c, 92),
            (Filter::New, tr("Neu", "New"), new, 76),
        ] {
            let selected = filter == self.view.filter;
            let a = Action::Filter(filter);
            let fg = if selected { TEAL } else { MUTED };
            let rc = Rect(x, y + 8, w, 36);
            if self.hover == a {
                f.boxx(rc, 6, 0xf2f7f6)
            }
            f.txt(Rect(x + 6, y + 8, w - 41, 36), label, 14, 600, fg, Left);
            f.boxx(
                Rect(x + w - 34, y + 16, 29, 20),
                6,
                if selected { 0xd8f5eb } else { 0xeff3f5 },
            );
            f.txt(
                Rect(x + w - 34, y + 15, 29, 22),
                count.to_string(),
                12,
                600,
                fg,
                Center,
            );
            if selected {
                f.boxx(Rect(x + 4, y + TABS - 3, w - 8, 3), 1, TEAL)
            }
            f.hit(rc, a);
            x += w + 5;
        }
        let r = l.search();
        f.outline(r, 8, if self.focused { TEAL } else { EDGE }, WHITE);
        f.hit(r, Action::Search);
        f.icon(r.0 + 17, r.1 + 17, "search", MUTED, WHITE);
        if !self.view.query.is_empty() {
            f.icon(r.0 + r.2 - 17, r.1 + 17, "close", MUTED, WHITE);
            f.hit(Rect(r.0 + r.2 - 30, r.1 + 1, 28, 32), Action::Clear)
        }
        let end = t.0 + t.2;
        self.button(
            f,
            Rect(end - 196, y + 9, 102, 34),
            Action::Density,
            ("density", tr("Kompakt", "Compact")),
            self.compact,
            true,
        );
        self.button(
            f,
            Rect(end - 87, y + 9, 76, 34),
            Action::ToggleMap,
            ("map", tr("Karte", "Map")),
            self.map,
            true,
        );
    }
    fn grid(&self, f: &mut Frame, r: Range, boxr: Rect) {
        let count = 1i32 << (32 - r.prefix);
        let cols = match r.prefix {
            24 | 25 => 32,
            26 | 27 => 16,
            28 | 29 => 8,
            _ => 4,
        };
        let rows = count / cols;
        let step = (boxr.2 / cols).min(boxr.3 / rows).min(32);
        let x0 = boxr.0 + (boxr.2 - step * cols) / 2;
        let y0 = boxr.1 + (boxr.3 - step * rows) / 2;
        for n in 0..count {
            let i = r.base + n as u32;
            let (x, y) = (x0 + n % cols * step, y0 + n / cols * step);
            let rc = Rect(x, y, step, step).inset(if step >= 14 { 2 } else { 1 });
            let color = if !r.has(i) {
                0x1a3b43
            } else if let Some(d) = self.view.devices.get(&i) {
                map_color(d.state)
            } else if self.checked[(i & 255) as usize] {
                0x365660
            } else {
                0x2a4b54
            };
            if self.view.selected == Some(i)
                || matches!(self.hover,Action::Cell(p)|Action::Row(p) if p==i)
            {
                f.boxx(rc.inset(-1), 2, WHITE);
                f.boxx(rc.inset(1), 2, color)
            } else {
                f.boxx(rc, 2, color)
            }
            if r.has(i) {
                f.hit(Rect(x, y, step, step), Action::Cell(i))
            }
        }
    }
    fn legend(&self, f: &mut Frame, r: Rect) {
        if let Action::Cell(i) = self.hover {
            let state = if let Some(d) = self.view.devices.get(&i) {
                format!("{}   {}", d.state.title(), d.label())
            } else if self.checked[(i & 255) as usize] {
                tr("Keine Antwort", "No response").into()
            } else {
                tr("Ungeprüft", "Not checked").into()
            };
            f.txt(
                r,
                format!("{}   ·   {}", ip(i), state),
                13,
                600,
                WHITE,
                Center,
            );
            return;
        }
        for (j, (s, t)) in [
            (State::Ping, "Ping"),
            (State::Arp, "ARP"),
            (State::Cache, "Cache"),
            (State::Local, "PC"),
        ]
        .iter()
        .enumerate()
        {
            let x = r.0 + r.2 * j as i32 / 4 + 5;
            f.dot(x, r.1 + r.3 / 2, 4, map_color(*s));
            f.txt(
                Rect(x + 11, r.1, r.2 / 4 - 14, r.3),
                *t,
                12,
                500,
                LIGHT,
                Left,
            )
        }
    }
    fn small_map(&self, f: &mut Frame, l: Layout) {
        let t = TOP;
        let w = l.width;
        let x = PAD + 19;
        f.boxx(Rect(PAD, t, w - 2 * PAD, 96), CARD, DARK);
        if let Some((a, r)) = self
            .adapter
            .as_ref()
            .and_then(|a| a.range().map(|r| (a, r)))
        {
            let width = (w - 546).clamp(256, 342);
            let x0 = (w - width) / 2;
            f.txt(
                Rect(x, t + 13, x0 - x - 8, 32),
                r.cidr(),
                20,
                650,
                WHITE,
                Left,
            );
            f.txt(
                Rect(x, t + 47, x0 - x - 8, 32),
                crate::tf!("Eigene IP   {}", "Local IP   {}", ip(a.addr)),
                14,
                400,
                LIGHT,
                Left,
            );
            self.grid(f, r, Rect(x0, t + 6, width, 84));
            let z = x0 + width + 9;
            f.txt(
                Rect(z, t + 13, w - z - x, 32),
                self.progress(),
                15,
                600,
                WHITE,
                Center,
            );
            self.legend(f, Rect(z, t + 47, w - z - x, 32))
        } else {
            f.txt(
                Rect(x, t, w - x * 2, 96),
                tr(
                    "Kein privater IPv4-Adapter aktiv",
                    "No active private IPv4 adapter",
                ),
                16,
                600,
                LIGHT,
                Center,
            )
        }
    }
}

/// Column widths respond to content. A MAC or IPv4 address needs a fixed minimum,
/// while device names, vendor and port lists benefit most from spare space.
fn columns(span: i32) -> [(Column, i32); 7] {
    let full = span >= 901;
    let extra = (span - if full { 901 } else { 750 }).max(0);
    let ipw = 138 + (extra / 14).min(42);
    let status = 102 + (extra / 25).min(30);
    let mac = 153 + (extra / 12).min(57);
    let ping = 59 + (extra / 20).min(31);
    let vendor = if full {
        118 + (extra * 17 / 100).min(194)
    } else {
        0
    };
    let ports = 139 + (extra * 32 / 100).min(438);
    let name = span - ipw - status - mac - ping - vendor - ports;
    [
        (Column::Address, ipw),
        (Column::Status, status),
        (Column::Name, name),
        (Column::Vendor, vendor),
        (Column::Mac, mac),
        (Column::Time, ping),
        (Column::Ports, ports),
    ]
}
fn port_color(p: u16) -> (Color, Color) {
    if p == 443 || p == 80 {
        (TEAL, 0xdff6ee)
    } else if Profile::Database.targets().contains(&p) {
        (0x6444a5, 0xf0ebff)
    } else {
        (0x255e92, 0xe9f3ff)
    }
}
impl Ui {
    fn table(&self, f: &mut Frame, l: Layout, ids: &[Ip]) {
        let t = l.table;
        let v = &self.view;
        f.outline(t, CARD, SOFT, WHITE);
        self.tabs(f, l);
        let y = t.1 + TABS;
        let left = t.0 + 16;
        let end = t.0 + t.2;
        let cols = columns(t.2 - 62);
        let mut x = left;
        f.boxx(Rect(t.0 + 1, y, t.2 - 2, HEADER), 0, 0xf2f6f7);
        f.boxx(Rect(t.0 + 1, y, t.2 - 2, 1), 0, SOFT);
        for (col, width) in cols {
            if width == 0 {
                continue;
            }
            let active = v.sort == col;
            let a = Action::Sort(col);
            let fg = if active || self.hover == a {
                TEAL
            } else {
                MUTED
            };
            f.txt(
                Rect(x, y, width - 7, HEADER),
                col.title(),
                13,
                600,
                fg,
                Left,
            );
            if active {
                let dx = match col {
                    Column::Address => 82,
                    Column::Status => 52,
                    Column::Name => 92,
                    Column::Vendor => 75,
                    Column::Mac => 98,
                    Column::Time => 40,
                    Column::Ports => 77,
                };
                f.icon(
                    x + dx.min(width - 9),
                    y + 17,
                    if v.descending { "down" } else { "up" },
                    fg,
                    WHITE,
                );
            }
            f.hit(Rect(x - 5, y, width, HEADER), a);
            x += width;
        }
        let cap = l.capacity();
        let offset = v.offset.min(ids.len().saturating_sub(cap));
        let last = (offset + cap).min(ids.len());
        let row_area = l.foot() - l.start();
        for (n, &i) in ids[offset..last].iter().enumerate() {
            let d = &v.devices[&i];
            let j = n as i32;
            let y = l.start() + row_area * j / cap as i32;
            let rh = l.start() + row_area * (j + 1) / cap as i32 - y;
            let hot = matches!(self.hover,Action::Row(k)|Action::Copy(k)|Action::Cell(k)|Action::More(k) if k==i);
            let chosen = Some(i) == v.selected;
            let bg = if chosen {
                0xe0f6ee
            } else if hot {
                0xeef7f6
            } else if n % 2 == 1 {
                0xf9fbfc
            } else {
                WHITE
            };
            let row = Rect(t.0 + 1, y, t.2 - 2, rh);
            f.boxx(row, 0, bg);
            f.hit(row, Action::Row(i));
            if chosen {
                f.boxx(Rect(t.0 + 1, y, 3, rh), 0, TEAL)
            }
            if n > 0 {
                f.boxx(Rect(left - 2, y, t.2 - 34, 1), 0, 0xeaf0f1)
            }
            let mut x = left;
            for (c, width) in cols {
                if width == 0 {
                    continue;
                }
                let rect = Rect(x, y, width - 9, rh);
                match c {
                    Column::Address => {
                        f.txt(rect, ip(i), 14, 600, if chosen { TEAL } else { INK }, Left)
                    }
                    Column::Status => {
                        let (fg, shade) = state_color(d.state);
                        let width = match d.state {
                            State::Local => 92,
                            State::Cache => 70,
                            State::Arp => 55,
                            State::Ping => 80,
                        };
                        f.boxx(Rect(x, y + rh / 2 - 10, width, 21), 7, shade);
                        f.dot(x + 11, y + rh / 2, 3, fg);
                        f.txt(
                            Rect(x + 20, y, width - 21, rh),
                            d.state.title(),
                            12,
                            600,
                            fg,
                            Left,
                        );
                    }
                    Column::Name => {
                        let ic = if d.gw {
                            "net"
                        } else if d.state == State::Local {
                            "local"
                        } else {
                            ""
                        };
                        let dx = if ic.is_empty() { 0 } else { 24 };
                        if dx != 0 {
                            f.icon(x + 9, y + rh / 2, ic, MUTED, bg)
                        }
                        let extra = if d.fresh { 38 } else { 0 };
                        f.txt(
                            Rect(x + dx, y, width - 9 - extra - dx, rh),
                            val(d.label()),
                            14,
                            if d.gw { 600 } else { 400 },
                            if d.label().is_empty() { DIM } else { INK },
                            Left,
                        );
                        if d.fresh {
                            f.txt(
                                Rect(x + width - 40, y, 34, rh),
                                tr("NEU", "NEW"),
                                11,
                                700,
                                TEAL,
                                Left,
                            )
                        }
                    }
                    Column::Vendor => f.txt(rect, val(vendor(d.mac)), 14, 400, INK, Left),
                    Column::Mac => f.txt(rect, val(&mac(d.mac)), 13, 400, MUTED, Left),
                    Column::Time => f.txt(
                        rect,
                        val(&d.time()),
                        13,
                        400,
                        if d.ms.is_some() { INK } else { DIM },
                        Left,
                    ),
                    Column::Ports => self.port_tags(f, d, rect),
                }
                x += width;
            }
            let act = Action::Copy(i);
            let rect = Rect(end - 46, y + (rh - 28) / 2, 28, 28);
            let c = if self.hover == act { 0xc9eee1 } else { bg };
            f.boxx(rect, 6, c);
            f.icon(
                rect.0 + 14,
                rect.1 + 14,
                "copy",
                if chosen || hot { TEAL } else { 0x879ba6 },
                c,
            );
            f.hit(rect, act);
        }
        if ids.len() > cap {
            let b = l.bar();
            let hh = (b.3 * cap as i32 / ids.len() as i32).max(25);
            let yy = b.1 + (b.3 - hh) * offset as i32 / (ids.len() - cap) as i32;
            f.boxx(
                Rect(b.0 + 2, yy, 5, hh),
                2,
                if self.hover == Action::Scroll {
                    0x7d969c
                } else {
                    0xb9cbd0
                },
            );
            f.hit(b, Action::Scroll)
        }
        if ids.is_empty() {
            let (title, sub) = if self.adapter.is_none() {
                (
                    tr("Kein aktiver Adapter", "No active adapter"),
                    tr(
                        "Ethernet oder WLAN verbinden und „Neu laden“ wählen.",
                        "Connect to Ethernet or Wi-Fi and select “Refresh”.",
                    ),
                )
            } else if v.filter == Filter::New && !self.has_previous {
                (
                    tr(
                        "Zum Vergleich zweimal scannen",
                        "Scan twice to compare results",
                    ),
                    tr(
                        "Hier erscheinen neu erkannte Geräte.",
                        "Newly detected devices will appear here.",
                    ),
                )
            } else if self.busy() {
                (
                    tr("Suche läuft …", "Scanning…"),
                    tr(
                        "Ergebnisse werden laufend ergänzt.",
                        "Results appear as devices respond.",
                    ),
                )
            } else {
                (
                    tr("Keine passenden Geräte", "No matching devices"),
                    tr(
                        "Filter oder Suchbegriff ändern.",
                        "Change your filter or search term.",
                    ),
                )
            };
            let y = (l.start() + l.foot()) / 2;
            f.txt(
                Rect(left, y - 32, t.2 - 32, 32),
                title,
                19,
                600,
                INK,
                Center,
            );
            f.txt(Rect(left, y, t.2 - 32, 30), sub, 14, 400, MUTED, Center);
        }
        let footer = l.foot();
        f.boxx(Rect(t.0 + 1, footer, t.2 - 2, 1), 0, SOFT);
        let warn = self.note.is_empty() && self.warning.is_some();
        let status = if !self.note.is_empty() {
            crate::i18n::message(&self.note)
        } else if let Some(warning) = self.warning {
            warning.text()
        } else if self.busy() {
            crate::tf!(
                "{}   ·   Esc zum Stoppen",
                "{}   ·   Esc to stop",
                self.progress()
            )
        } else if self.pending > 0 {
            crate::tf!(
                "Namensauflösung   ·   {} ausstehend",
                "Name resolution   ·   {} pending",
                self.pending
            )
        } else if self.adapter.is_none() {
            tr("Kein aktiver Adapter", "No active adapter").into()
        } else if self.phase == Phase::Ready {
            crate::tf!(
                "Bereit   ·   {}   ·   F5 startet den Scan",
                "Ready   ·   {}   ·   Press F5 to scan",
                if self.thorough {
                    tr("Gründlich", "Thorough")
                } else {
                    tr("Schnell", "Fast")
                }
            )
        } else if self.phase == Phase::Stopped {
            tr(
                "Teilansicht nach Abbruch",
                "Scan cancelled · partial results",
            )
            .into()
        } else {
            crate::tf!(
                "Scan um {}    ·    {}    ·    Rechtsklick für Aktionen",
                "Scan at {}    ·    {}    ·    Right-click for actions",
                self.when,
                self.progress()
            )
        };
        f.dot(
            left + 4,
            footer + 18,
            4,
            if warn { 0xc46826 } else { 0x13af87 },
        );
        let language = l.language();
        f.language_button(language, self.hover == Action::Language);
        f.txt(
            Rect(left + 17, footer, language.0 - left - 27, FOOT),
            status,
            13,
            400,
            if warn { 0x98451a } else { MUTED },
            Left,
        );
        f.txt(
            Rect(end - 219, footer, 123, FOOT),
            if ids.is_empty() {
                tr("0 Geräte", "0 devices").into()
            } else {
                crate::tf!("{}–{} von {}", "{}–{} of {}", offset + 1, last, ids.len())
            },
            13,
            500,
            MUTED,
            Right,
        );
        for (a, x, ic, ok) in [
            (Action::Prev, end - 82, "up", offset > 0),
            (Action::Next, end - 45, "down", last < ids.len()),
        ] {
            let r = Rect(x, footer + 4, 30, 29);
            let bg = if self.hover == a && ok {
                0xe4f0ef
            } else {
                WHITE
            };
            f.boxx(r, 6, bg);
            f.icon(x + 15, footer + 18, ic, if ok { INK } else { 0xb3c3ca }, bg);
            if ok {
                f.hit(r, a)
            }
        }
    }
    fn port_tags(&self, f: &mut Frame, d: &Device, rect: Rect) {
        let mut open = d.report.open();
        open.sort_by_key(|p| (!matches!(*p, 80 | 443), *p));
        if open.is_empty() {
            f.txt(
                rect,
                PortState::from_report(&d.report).table_text(),
                13,
                400,
                MUTED,
                Left,
            );
            return;
        }
        let Rect(mut x, y, _, h) = rect;
        let end = rect.0 + rect.2;
        for (j, &port) in open.iter().enumerate() {
            let w = if port < 100 {
                31
            } else if port < 1000 {
                38
            } else {
                44
            };
            if x + w + if j + 1 < open.len() { 33 } else { 0 } > end {
                let r = Rect(x, y + h / 2 - 11, 30, 22);
                let a = Action::More(d.addr);
                f.boxx(r, 6, if self.hover == a { 0xd5f3e7 } else { 0xeaf0f2 });
                f.txt(r, format!("+{}", open.len() - j), 12, 600, TEAL, Center);
                f.hit(r, a);
                break;
            }
            let (fg, bg) = port_color(port);
            f.boxx(Rect(x, y + h / 2 - 10, w, 21), 6, bg);
            f.txt(Rect(x, y, w, h), port.to_string(), 13, 600, fg, Center);
            x += w + 4;
        }
    }
}

impl Ui {
    fn panel(&self, f: &mut Frame, r: Rect, ids: &[Ip], capacity: usize) {
        let Rect(x, y, w, h) = r;
        let left = x + 19;
        let width = w - 38;
        let right = left + width;
        let net_h = if h >= 754 { 264 } else { 211 };
        f.boxx(Rect(x, y, w, net_h), CARD, DARK);
        f.txt(
            Rect(left, y + 11, 137, 26),
            tr("Netzkarte", "Network map"),
            15,
            600,
            WHITE,
            Left,
        );
        f.txt(
            Rect(left + 119, y + 11, width - 119, 26),
            self.progress(),
            13,
            500,
            LIGHT,
            Right,
        );
        if let Some((a, range)) = self
            .adapter
            .as_ref()
            .and_then(|a| a.range().map(|r| (a, r)))
        {
            f.txt(
                Rect(left, y + 40, width, 31),
                range.cidr(),
                22,
                650,
                WHITE,
                Left,
            );
            self.grid(f, range, Rect(left - 3, y + 78, width + 6, 91));
            self.legend(f, Rect(left, y + 170, width, 32));
            if net_h > 211 {
                f.boxx(Rect(left, y + 207, width, 1), 0, 0x325059);
                let half = width / 2;
                for (j, (t, i)) in [
                    (tr("Eigene IP", "Local IP"), Some(a.addr)),
                    ("Gateway", a.gateway),
                ]
                .iter()
                .enumerate()
                {
                    let xx = left + (half + 8) * j as i32;
                    f.txt(Rect(xx, y + 212, half - 5, 20), *t, 12, 400, LIGHT, Left);
                    f.txt(
                        Rect(xx, y + 230, half - 5, 23),
                        i.map(ip).unwrap_or("–".into()),
                        14,
                        600,
                        WHITE,
                        Left,
                    )
                }
            }
        } else {
            f.txt(
                Rect(left, y + 69, width, 35),
                tr("Kein lokales Netz", "No local network"),
                20,
                600,
                WHITE,
                Left,
            );
            f.txt(
                Rect(left, y + 107, width, 30),
                tr(
                    "Ethernet oder WLAN verbinden.",
                    "Connect to Ethernet or Wi-Fi.",
                ),
                14,
                400,
                LIGHT,
                Left,
            );
        }
        let top = y + net_h + PAD;
        let bottom = y + h;
        let room = bottom - top;
        let selected = self.view.selected.filter(|i| ids.contains(i));
        let first = self.view.offset.min(ids.len().saturating_sub(capacity));
        let preview = selected.or_else(|| ids.get(first).copied());
        f.outline(Rect(x, top, w, room), CARD, SOFT, WHITE);
        let Some(d) = preview.and_then(|i| self.view.devices.get(&i)) else {
            f.txt(
                Rect(left, top + 14, width, 31),
                tr("Gerätedetails", "Device details"),
                17,
                600,
                INK,
                Left,
            );
            f.txt(
                Rect(left, top + 54, width, 28),
                tr(
                    "Keine Geräte in dieser Ansicht.",
                    "No devices in this view.",
                ),
                14,
                400,
                MUTED,
                Left,
            );
            return;
        };
        let i = d.addr;
        let title = if selected.is_some() {
            tr("Gerätedetails", "Device details")
        } else {
            tr("Gerätevorschau", "Device preview")
        };
        f.txt(
            Rect(left, top + 9, width - 96, 35),
            title,
            15,
            600,
            INK,
            Left,
        );
        let (fg, shade) = state_color(d.state);
        let tag = Rect(right - 91, top + 15, 91, 23);
        f.boxx(tag, 7, shade);
        f.txt(tag, d.state.title(), 12, 600, fg, Center);
        let name = if d.label().is_empty() {
            tr("Ohne Gerätenamen", "Unnamed device")
        } else {
            d.label()
        };
        f.boxx(Rect(left, top + 53, 41, 41), 11, 0xe3f6f1);
        f.icon(
            left + 20,
            top + 73,
            if d.gw { "net" } else { "local" },
            TEAL,
            0xe3f6f1,
        );
        f.txt(
            Rect(left + 54, top + 47, width - 90, 27),
            name,
            17,
            600,
            INK,
            Left,
        );
        f.txt(
            Rect(left + 54, top + 73, width - 90, 22),
            ip(i),
            14,
            500,
            MUTED,
            Left,
        );
        self.button(
            f,
            Rect(right - 32, top + 57, 32, 32),
            Action::Copy(i),
            ("copy", ""),
            false,
            true,
        );
        let step = if room >= 516 {
            35
        } else if room >= 420 {
            30
        } else {
            26
        };
        let fields = [
            (tr("Hersteller", "Vendor"), val(vendor(d.mac)).to_string()),
            (
                tr("MAC-Adresse", "MAC address"),
                val(&mac(d.mac)).to_string(),
            ),
            ("Ping", val(&d.time()).to_string()),
            (
                tr("Portprofil", "Port profile"),
                if d.report.results.is_empty() {
                    "–".into()
                } else {
                    d.report.profile_label().into()
                },
            ),
        ];
        let fy = top + 110;
        f.boxx(Rect(left, fy - 3, width, 1), 0, SOFT);
        for (n, (label, value)) in fields.iter().enumerate() {
            let yy = fy + n as i32 * step;
            f.txt(Rect(left, yy, 103, step), *label, 13, 400, MUTED, Left);
            f.txt(
                Rect(left + 103, yy, width - 103, step),
                value.clone(),
                14,
                500,
                INK,
                Right,
            );
        }
        let mut pos = fy + 4 * step + if room < 360 { 2 } else { 7 };
        let action_y = bottom - 53;
        f.boxx(Rect(left, pos, width, 1), 0, SOFT);
        pos += 7;
        let open = d.report.open();
        let can_web = d.state != State::Cache
            && self.phase != Phase::Failed
            && d.report.url(i, None).is_some();
        let web_label = if d.report.has(443) {
            tr("HTTPS öffnen", "Open HTTPS")
        } else {
            tr("HTTP öffnen", "Open HTTP")
        };
        let inline = can_web && room < 404;
        let button_y = action_y - if can_web && !inline { 45 } else { 0 };
        let state = PortState::from_report(&d.report);
        f.txt(
            Rect(left, pos, width - 130, 28),
            tr("TCP-Prüfung", "TCP checks"),
            14,
            600,
            INK,
            Left,
        );
        f.txt(
            Rect(right - 130, pos, 130, 28),
            state.summary(open.len()),
            14,
            600,
            state.color(),
            Right,
        );
        pos += 31;
        if open.is_empty() {
            let label = match state {
                PortState::Unchecked if d.state == State::Cache => tr(
                    "Cache-Eintrag · Ports ungeprüft",
                    "Cached device · ports not checked",
                ),
                PortState::Unchecked => tr("Noch keine Portprüfung", "Ports not checked yet"),
                PortState::Pending => tr(
                    "Noch kein bestätigter Treffer",
                    "No confirmed connections yet",
                ),
                PortState::Incomplete => tr(
                    "Zeitlimit oder Verbindungsfehler",
                    "Timeout or connection error",
                ),
                PortState::Cancelled => tr("Prüfung vorzeitig beendet", "Check stopped early"),
                PortState::Finished => tr("Alle Verbindungen abgelehnt", "All connections refused"),
            };
            if button_y - pos >= 24 {
                f.txt(Rect(left, pos, width, 24), label, 13, 400, MUTED, Left)
            }
            if d.state == State::Cache && button_y - pos >= 112 {
                let y = pos + 42;
                f.boxx(Rect(left, y, width, 58), 8, 0xf2f7f8);
                f.txt(
                    Rect(left + 12, y + 5, width - 24, 24),
                    tr(
                        "Windows kennt diese Adresse.",
                        "Windows has cached this address.",
                    ),
                    13,
                    600,
                    INK,
                    Left,
                );
                f.txt(
                    Rect(left + 12, y + 28, width - 24, 24),
                    tr(
                        "Die Erreichbarkeit ist unbestätigt.",
                        "Reachability is unconfirmed.",
                    ),
                    13,
                    400,
                    MUTED,
                    Left,
                );
            }
        } else {
            let avail = (button_y - pos - 4).max(0);
            let row_h = if avail >= 175 { 32 } else { 27 };
            let n = avail / row_h;
            if n < open.len() as i32 {
                if avail >= 21 {
                    self.port_tags(f, d, Rect(left, pos, width, 23))
                }
            } else {
                for (j, &port) in open.iter().enumerate() {
                    let yy = pos + row_h * j as i32;
                    let (txt, shade) = port_color(port);
                    let rect = Rect(left, yy + row_h / 2 - 10, 52, 21);
                    f.boxx(rect, 5, shade);
                    f.txt(rect, port.to_string(), 13, 600, txt, Center);
                    f.txt(
                        Rect(left + 65, yy, width - 76, row_h),
                        hint(port, false),
                        14,
                        400,
                        INK,
                        Left,
                    );
                }
            }
        }
        if inline {
            let half = (width - 8) / 2;
            self.button(
                f,
                Rect(left, action_y, half, 36),
                Action::OpenFor(i),
                ("", web_label),
                true,
                true,
            );
            self.button(
                f,
                Rect(left + half + 8, action_y, width - half - 8, 36),
                Action::More(i),
                ("", tr("Portübersicht", "Port overview")),
                false,
                true,
            );
        } else {
            if can_web {
                self.button(
                    f,
                    Rect(left, button_y, width, 36),
                    Action::OpenFor(i),
                    ("", web_label),
                    true,
                    true,
                );
            }
            self.button(
                f,
                Rect(left, action_y, width, 36),
                Action::More(i),
                ("", tr("Portübersicht öffnen", "Open port overview")),
                false,
                true,
            );
        }
    }
}

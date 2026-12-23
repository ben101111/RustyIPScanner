use crate::i18n::{is_english, tr, Warning};
use crate::model::*;
use crate::services::*;
pub type Color = u32;
const WHITE: Color = 0xffffff;
const BG: Color = 0xf3f6f7;
const INK: Color = 0x122933;
const MUTED: Color = 0x5a707b;
const SOFT: Color = 0xe0e7e9;
const TEAL: Color = 0x007665;
const DARK: Color = 0x102e36;
const MINT: Color = 0x65efbd;
const LIGHT: Color = 0xb3cdd0;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect(pub i32, pub i32, pub i32, pub i32);
impl Rect {
    pub fn has(self, x: i32, y: i32) -> bool {
        x >= self.0 && x < self.0 + self.2 && y >= self.1 && y < self.1 + self.3
    }
    pub fn inset(self, d: i32) -> Self {
        Self(self.0 + d, self.1 + d, self.2 - 2 * d, self.3 - 2 * d)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Action {
    #[default]
    None,
    Scan,
    Adapter,
    ToggleMap,
    Density,
    OpenFor(Ip),
    Help,
    Language,
    Options,
    Export,
    Profile,
    Return,
    Inspect,
    Inventory,
    Web,
    DetailProfile,
    Filter(Filter),
    Sort(Column),
    Row(Ip),
    More(Ip),
    Copy(Ip),
    Cell(Ip),
    Prev,
    Next,
    Search,
    Clear,
    Scroll,
}
#[derive(Clone, Copy)]
pub enum Align {
    Left,
    Center,
    Right,
}
use Align::*;
pub enum Draw {
    Box(Rect, i32, Color),
    Line(i32, i32, i32, i32, f32, Color),
    Text(Rect, String, i32, i32, Color, Align),
}
#[derive(Default)]
pub struct Frame {
    pub shapes: Vec<Draw>,
    pub areas: Vec<(Rect, Action)>,
}
impl Frame {
    pub fn at(&self, x: i32, y: i32) -> Action {
        self.areas
            .iter()
            .rev()
            .find(|(r, _)| r.has(x, y))
            .map(|(_, a)| *a)
            .unwrap_or_default()
    }
    fn hit(&mut self, r: Rect, a: Action) {
        self.areas.push((r, a))
    }
    fn boxx(&mut self, r: Rect, rad: i32, c: Color) {
        if r.2 > 0 && r.3 > 0 {
            self.shapes.push(Draw::Box(r, rad, c))
        }
    }
    fn dot(&mut self, x: i32, y: i32, r: i32, c: Color) {
        self.boxx(Rect(x - r, y - r, 2 * r, 2 * r), r, c)
    }
    fn line(&mut self, x: i32, y: i32, x1: i32, y1: i32, s: f32, c: Color) {
        self.shapes.push(Draw::Line(x, y, x1, y1, s, c))
    }
    fn path(&mut self, x: i32, y: i32, pts: &[(i32, i32)], w: f32, c: Color) {
        for pair in pts.windows(2) {
            self.line(
                x + pair[0].0,
                y + pair[0].1,
                x + pair[1].0,
                y + pair[1].1,
                w,
                c,
            )
        }
    }
    fn txt(
        &mut self,
        r: Rect,
        s: impl Into<String>,
        size: i32,
        weight: i32,
        c: Color,
        align: Align,
    ) {
        if r.2 > 0 && r.3 > 0 {
            self.shapes
                .push(Draw::Text(r, s.into(), size, weight, c, align))
        }
    }
    fn outline(&mut self, r: Rect, radius: i32, outer: Color, inner: Color) {
        self.boxx(r, radius, outer);
        self.boxx(r.inset(1), radius - 1, inner)
    }
    fn language_button(&mut self, r: Rect, hot: bool) {
        let Rect(x, y, w, h) = r;
        let bg = if hot { 0xe9f7f3 } else { WHITE };
        self.outline(r, 7, if hot { TEAL } else { SOFT }, bg);
        let english = is_english();
        for (label, dx, active) in [("DE", 5, !english), ("EN", 40, english)] {
            if active {
                self.boxx(Rect(x + dx, y + 4, 26, h - 8), 5, 0xd8f5eb);
            }
            self.txt(
                Rect(x + dx, y, 26, h),
                label,
                12,
                if active { 700 } else { 500 },
                if active { TEAL } else { MUTED },
                Center,
            );
        }
        self.txt(Rect(x + 31, y, 9, h), "/", 12, 400, MUTED, Center);
        self.icon(x + w - 13, y + h / 2, "down", MUTED, bg);
        self.hit(r, Action::Language);
    }
    fn icon(&mut self, x: i32, y: i32, name: &str, c: Color, bg: Color) {
        let mut path = |pts: &[(i32, i32)]| self.path(x, y, pts, 1.65, c);
        match name {
            "density" => {
                for dy in [-5, 0, 5] {
                    self.line(x - 6, y + dy, x + 6, y + dy, 1.5, c)
                }
            }
            "map" => {
                for xx in [-5, 0, 5] {
                    for yy in [-5, 0, 5] {
                        self.boxx(Rect(x + xx - 1, y + yy - 1, 3, 3), 1, c)
                    }
                }
            }
            "down" => path(&[(-4, -2), (0, 2), (4, -2)]),
            "up" => path(&[(-4, 2), (0, -2), (4, 2)]),
            "go" => path(&[(-4, -7), (6, 0), (-4, 7), (-4, -7)]),
            "stop" => self.boxx(Rect(x - 6, y - 6, 12, 12), 2, c),
            "search" => {
                self.dot(x - 2, y - 2, 7, c);
                self.dot(x - 2, y - 2, 5, bg);
                self.line(x + 3, y + 3, x + 8, y + 8, 2., c)
            }
            "save" => {
                path(&[(-7, 4), (-7, 8), (7, 8), (7, 4)]);
                path(&[(-4, -1), (0, 3), (4, -1)]);
                path(&[(0, 3), (0, -8)])
            }
            "settings" => {
                for (dy, dx) in [(-5, 3), (4, -3)] {
                    self.line(x - 8, y + dy, x + 8, y + dy, 1.7, c);
                    self.dot(x + dx, y + dy, 4, c);
                    self.dot(x + dx, y + dy, 2, bg)
                }
            }
            "help" => {
                self.dot(x, y, 9, c);
                self.dot(x, y, 7, bg);
                self.txt(Rect(x - 7, y - 9, 14, 17), "?", 13, 700, c, Center)
            }
            "copy" => {
                self.outline(Rect(x - 7, y - 7, 11, 12), 3, c, bg);
                self.outline(Rect(x - 3, y - 3, 11, 12), 3, c, bg)
            }
            "local" => {
                self.outline(Rect(x - 8, y - 7, 16, 12), 2, c, bg);
                self.line(x, y + 5, x, y + 8, 1.6, c);
                self.line(x - 5, y + 8, x + 5, y + 8, 1.6, c)
            }
            "net" => {
                path(&[(-6, 4), (-6, 0), (6, 0), (6, 4)]);
                path(&[(0, -5), (0, 0)]);
                for (u, v) in [(0, -6), (-6, 6), (6, 6)] {
                    self.boxx(Rect(x + u - 3, y + v - 3, 6, 6), 2, c)
                }
            }
            "close" => {
                path(&[(-4, -4), (4, 4)]);
                path(&[(4, -4), (-4, 4)])
            }
            _ => {}
        }
    }
}
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Ready,
    Scanning,
    Stopping,
    Finished,
    Stopped,
    Failed,
}
pub struct Ui {
    pub compact: bool,
    pub map: bool,
    pub profile: Profile,
    pub detail: Option<Detail>,
    pub task: Option<Task>,
    pub service_done: usize,
    pub service_total: usize,
    pub adapter: Option<Adapter>,
    pub view: View,
    pub phase: Phase,
    pub hover: Action,
    pub checked: [bool; 256],
    pub done: usize,
    pub seconds: f32,
    pub thorough: bool,
    pub dns: bool,
    pub pending: usize,
    pub note: String,
    pub warning: Option<Warning>,
    pub focused: bool,
    pub when: String,
    pub has_previous: bool,
}
impl Default for Ui {
    fn default() -> Self {
        Self {
            adapter: None,
            compact: true,
            map: true,
            profile: Profile::Off,
            detail: None,
            task: None,
            service_done: 0,
            service_total: 0,
            view: View::default(),
            phase: Phase::Ready,
            hover: Action::None,
            checked: [false; 256],
            done: 0,
            seconds: 0.,
            thorough: false,
            dns: true,
            pending: 0,
            note: String::new(),
            warning: None,
            focused: false,
            when: String::new(),
            has_previous: false,
        }
    }
}
pub const M: i32 = 24;
pub const BOTTOM: i32 = 46;
#[path = "dashboard.rs"]
mod dashboard;
pub use dashboard::Layout;
fn map_color(s: State) -> Color {
    match s {
        State::Local => 0xc2afff,
        State::Ping => MINT,
        State::Arp => 0x6acdfa,
        State::Cache => 0x92a6b0,
    }
}
fn state_color(s: State) -> (Color, Color) {
    match s {
        State::Local => (0x664bb0, 0xf0ebff),
        State::Ping => (0x007356, 0xdef7ed),
        State::Arp => (0x096897, 0xe1f3fe),
        State::Cache => (0x576a75, 0xeef2f4),
    }
}
fn val(s: &str) -> &str {
    if s.is_empty() {
        "–"
    } else {
        s
    }
}
impl Ui {
    pub fn busy(&self) -> bool {
        self.scanning() || self.task.is_some()
    }
    pub fn scanning(&self) -> bool {
        matches!(self.phase, Phase::Scanning | Phase::Stopping)
    }
}
// A zero count is conclusive only if every attempted connection was refused.
#[derive(Clone, Copy)]
enum PortState {
    Unchecked,
    Pending,
    Incomplete,
    Cancelled,
    Finished,
}
impl PortState {
    fn from_report(report: &Report) -> Self {
        if report.results.is_empty() {
            Self::Unchecked
        } else if report.pending() {
            Self::Pending
        } else if report
            .results
            .iter()
            .any(|&(_, status)| status == Check::Cancelled)
        {
            Self::Cancelled
        } else if report
            .results
            .iter()
            .any(|&(_, status)| matches!(status, Check::Timeout | Check::Error))
        {
            Self::Incomplete
        } else {
            Self::Finished
        }
    }
    fn table_text(self) -> &'static str {
        match self {
            Self::Unchecked => "–",
            Self::Pending => tr("Prüfe …", "Checking…"),
            Self::Incomplete => tr("Unklar", "Unknown"),
            Self::Cancelled => tr("Abgebrochen", "Cancelled"),
            Self::Finished => tr("Keine", "None"),
        }
    }
    fn summary(self, open: usize) -> String {
        match self {
            Self::Finished => crate::tf!("{open} erreichbar", "{open} reachable"),
            _ if open > 0 => crate::tf!("{open} bestätigt", "{open} confirmed"),
            Self::Unchecked => tr("Ungeprüft", "Not checked").into(),
            Self::Pending => tr("Prüfung läuft", "Checking…").into(),
            Self::Incomplete => tr("Unklar", "Unknown").into(),
            Self::Cancelled => tr("Abgebrochen", "Cancelled").into(),
        }
    }
    fn color(self) -> Color {
        match self {
            Self::Cancelled | Self::Incomplete => 0x98451a,
            Self::Finished => TEAL,
            _ => MUTED,
        }
    }
}
pub fn detail_capacity(h: i32) -> usize {
    ((h - 272 - BOTTOM) / 42).max(1) as usize
}
impl Ui {
    fn details(&self, w: i32, h: i32, detail: &Detail, d: &Device) -> Frame {
        let mut f = Frame::default();
        f.boxx(Rect(0, 0, w, h), 0, BG);
        let mut button =
            |a: Action, x: i32, y: i32, width: i32, t: &str, enabled: bool, main: bool| {
                let r = Rect(x, y, width, 38);
                let hot = self.hover == a && enabled;
                let (c, bg, border) = if !enabled {
                    (0x899ca4, 0xeaf0f1, SOFT)
                } else if main {
                    (WHITE, if hot { 0x005c50 } else { TEAL }, TEAL)
                } else {
                    (INK, if hot { 0xe0f3ed } else { WHITE }, 0xd2dfe1)
                };
                f.outline(r, 9, border, bg);
                f.txt(r, t, 14, 600, c, Center);
                if enabled {
                    f.hit(r, a)
                }
            };
        let can = d.state != State::Cache && self.phase != Phase::Failed;
        let web = d.report.url(d.addr, None);
        button(
            Action::Return,
            M,
            17,
            116,
            tr("‹  Zur Liste", "‹  Back to list"),
            true,
            false,
        );
        button(
            Action::Export,
            w - M - 125,
            17,
            125,
            tr("CSV-Export", "Export CSV"),
            detail.len(&d.report) > 0,
            false,
        );
        button(
            Action::Web,
            w - M - 310,
            17,
            174,
            if d.report.has(443) {
                tr("HTTPS öffnen", "Open HTTPS")
            } else if web.is_some() {
                tr("HTTP öffnen", "Open HTTP")
            } else {
                tr("Web prüfen", "Check web access")
            },
            can && (!self.busy() || web.is_some()),
            true,
        );
        let profile = matches!(detail.page, Page::Profile);
        let op = if self.busy() {
            Action::Scan
        } else if profile {
            Action::DetailProfile
        } else {
            Action::Inventory
        };
        button(
            op,
            w - M - 191,
            179,
            174,
            if self.busy() {
                tr("Stoppen", "Stop")
            } else if profile {
                tr("Profil prüfen   ▾", "Run profile   ▾")
            } else {
                tr("Aktualisieren", "Refresh")
            },
            self.busy() || can,
            false,
        );
        f.txt(
            Rect(M + 137, 14, 280, 44),
            tr("Portübersicht", "Port overview"),
            20,
            650,
            INK,
            Left,
        );
        f.boxx(Rect(M, 69, w - 2 * M, 87), 15, DARK);
        let left = M + 22;
        let span = w - 2 * left;
        f.txt(Rect(left, 79, 235, 37), ip(d.addr), 24, 650, WHITE, Left);
        f.txt(
            Rect(left, 116, 227, 26),
            d.state.title(),
            14,
            500,
            LIGHT,
            Left,
        );
        f.boxx(Rect(left + 236, 87, 1, 51), 0, 0x365660);
        f.txt(
            Rect(left + 256, 81, span - 432, 33),
            val(d.label()),
            17,
            600,
            WHITE,
            Left,
        );
        f.txt(
            Rect(left + 256, 115, span - 377, 28),
            format!("{}   ·   {}", val(&mac(d.mac)), val(vendor(d.mac))),
            14,
            400,
            LIGHT,
            Left,
        );
        let n = detail.len(&d.report);
        let (count, count_color) = if profile {
            let state = PortState::from_report(&d.report);
            let tint = match state {
                PortState::Finished => MINT,
                PortState::Cancelled | PortState::Incomplete => 0xffcb93,
                _ => LIGHT,
            };
            (state.summary(d.report.open().len()), tint)
        } else if matches!(detail.page, Page::Table(_)) {
            (
                if n == 1 {
                    tr("1 Bindung", "1 binding").into()
                } else {
                    crate::tf!("{n} Bindungen", "{n} bindings")
                },
                MINT,
            )
        } else {
            ("Windows".into(), LIGHT)
        };
        f.txt(
            Rect(w - left - 161, 80, 161, 34),
            count,
            17,
            600,
            count_color,
            Right,
        );
        f.outline(Rect(M, 166, w - 2 * M, h - 171), 14, SOFT, WHITE);
        for (x, ww, label, a, active) in [
            (
                left,
                136,
                tr("TCP-Prüfung", "TCP checks"),
                Action::Inspect,
                profile,
            ),
            (
                left + 158,
                195,
                tr("Alle Windows-Ports", "All Windows ports"),
                Action::Inventory,
                !profile,
            ),
        ] {
            let rect = Rect(x, 177, ww, 42);
            if self.hover == a && !self.busy() {
                f.boxx(rect, 8, 0xf2f7f7)
            }
            f.txt(
                rect,
                label,
                15,
                600,
                if active { TEAL } else { MUTED },
                Center,
            );
            if active {
                f.boxx(Rect(x + 4, 229, ww - 8, 3), 1, TEAL)
            }
            if !self.busy() && (!active) && (a != Action::Inventory || can) {
                f.hit(rect, a)
            }
        }
        let foot = h - BOTTOM;
        match &detail.page {
            Page::Error(_) | Page::Loading => {
                let y = (foot + 232) / 2;
                let (title, reason) = if let Page::Error(msg) = &detail.page {
                    (
                        tr("Portliste nicht verfügbar", "Port list unavailable"),
                        crate::i18n::message(msg),
                    )
                } else {
                    (
                        tr("Windows-Portliste wird geladen …", "Loading Windows ports…"),
                        tr(
                            "Die Abfrage lässt sich mit Esc beenden.",
                            "Press Esc to cancel.",
                        )
                        .to_owned(),
                    )
                };
                f.txt(Rect(left, y - 46, span, 40), title, 21, 600, INK, Center);
                f.txt(Rect(left, y, span, 32), reason, 15, 400, MUTED, Center);
            }
            _ if n == 0 => {
                let y = (foot + 232) / 2;
                f.txt(
                    Rect(left, y - 39, span, 35),
                    if profile {
                        tr("Noch keine Portprüfung", "Ports not checked yet")
                    } else {
                        tr(
                            "Keine passenden IPv4-Bindungen",
                            "No matching IPv4 bindings",
                        )
                    },
                    20,
                    600,
                    INK,
                    Center,
                );
                f.txt(
                    Rect(left, y, span, 34),
                    if !can {
                        tr("Bitte zuerst die Geräteliste neu scannen.", "Scan for devices again first.")
                    } else if profile {
                        tr("Über „Profil prüfen“ kannst du die Prüfung für diese IP starten.", "Select “Run profile” to check this IP address.")
                    } else {
                        tr("Für die gewählte IP wurden keine TCP-Listener oder UDP-Endpunkte gemeldet.", "Windows reported no TCP listeners or UDP endpoints for this IP address.")
                    },
                    14,
                    400,
                    MUTED,
                    Center,
                );
            }
            _ => {
                let labels = if profile {
                    [
                        tr("Protokoll", "Protocol"),
                        "Port",
                        tr("Übliche Zuordnung", "Typical service"),
                        tr("Profil", "Profile"),
                        tr("Verbindung", "Connection"),
                    ]
                } else {
                    [
                        tr("Protokoll", "Protocol"),
                        "Port",
                        tr("Übliche Zuordnung", "Typical service"),
                        tr("Bindung / PID", "Binding / PID"),
                        "Status",
                    ]
                };
                let widths = [
                    span * 14 / 100,
                    span * 12 / 100,
                    span * 27 / 100,
                    span * 26 / 100,
                    span * 21 / 100,
                ];
                f.boxx(Rect(M + 1, 232, w - 2 * M - 2, 40), 0, 0xf3f7f8);
                let mut x = left;
                for (j, t) in labels.iter().enumerate() {
                    f.txt(Rect(x, 232, widths[j] - 6, 40), *t, 13, 600, MUTED, Left);
                    x += widths[j];
                }
                for (k, i) in (detail.offset..n).take(detail_capacity(h)).enumerate() {
                    let y = 272 + k as i32 * 42;
                    let (proto, p, udp, target, state, color) =
                        if let Page::Table(table) = &detail.page {
                            let l = table[i];
                            (
                                l.proto(),
                                l.port,
                                l.udp,
                                format!("{}  /  {}", l.binding(d.addr), l.pid),
                                l.description(),
                                0x136b97,
                            )
                        } else {
                            let (p, c) = d.report.results[i];
                            (
                                "TCP",
                                p,
                                false,
                                d.report.profile_label().into(),
                                c.label(),
                                match c {
                                    Check::Open => TEAL,
                                    Check::Timeout | Check::Error => 0xaa5319,
                                    _ => MUTED,
                                },
                            )
                        };
                    if k > 0 {
                        f.boxx(Rect(left, y, span, 1), 0, 0xeaf0f1)
                    }
                    let mut x = left;
                    for (j, t) in [
                        proto.to_string(),
                        p.to_string(),
                        hint(p, udp).into(),
                        target,
                        state.into(),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        if j == 4 {
                            f.dot(x + 4, y + 21, 4, color)
                        }
                        let dx = if j == 4 { 17 } else { 0 };
                        f.txt(
                            Rect(x + dx, y, widths[j] - 8 - dx, 42),
                            t,
                            14,
                            if j == 1 || j == 4 { 600 } else { 400 },
                            if j == 4 { color } else { INK },
                            Left,
                        );
                        x += widths[j];
                    }
                }
            }
        }
        f.boxx(Rect(M + 1, foot, w - 2 * M - 2, 1), 0, SOFT);
        let status = if !self.note.is_empty() {
            crate::i18n::message(&self.note)
        } else if let Some(warning) = self.warning {
            warning.text()
        } else if profile {
            tr(
                "Dienstnamen richten sich nach der Portnummer.",
                "The port number suggests a service but does not confirm it.",
            )
            .to_owned()
        } else {
            tr(
                "Die Firewall kann Zugriffe auf gebundene Ports blockieren.",
                "The firewall may block access to bound ports.",
            )
            .to_owned()
        };
        let language = self.layout(w, h).language();
        f.txt(
            Rect(left, foot, language.0 - left - 10, 40),
            status,
            13,
            400,
            MUTED,
            Left,
        );
        f.language_button(language, self.hover == Action::Language);
        let end = (detail.offset + detail_capacity(h)).min(n);
        if n > 0 {
            f.txt(
                Rect(w - M - 278, foot, 174, 40),
                crate::tf!("{}–{} von {}", "{}–{} of {}", detail.offset + 1, end, n),
                13,
                500,
                MUTED,
                Right,
            );
            for (a, x, icon, ok) in [
                (Action::Prev, w - M - 87, "up", detail.offset > 0),
                (Action::Next, w - M - 52, "down", end < n),
            ] {
                let r = Rect(x, foot + 5, 30, 30);
                let bg = if ok && self.hover == a {
                    0xe4f0ef
                } else {
                    WHITE
                };
                f.boxx(r, 7, bg);
                f.icon(x + 15, foot + 20, icon, if ok { INK } else { 0xb3c3ca }, bg);
                if ok {
                    f.hit(r, a)
                }
            }
        }
        f
    }
}

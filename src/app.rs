use crate::i18n::{messages as msg, Warning};
use crate::services::*;
use crate::{engine::*, model::*, ui::*};
use std::sync::{
    atomic::{AtomicBool, Ordering::Relaxed},
    mpsc::{self, Receiver, Sender},
    Arc, Mutex,
};
use std::{
    collections::{btree_map::Entry, BTreeMap},
    thread,
    time::{Duration, Instant},
};
struct Lookup {
    ip: Ip,
    stop: Stop,
    reply: Sender<(Ip, String)>,
}
pub struct App {
    pub client: Option<Arc<dyn Client>>,
    pub worker: Option<Worker>,
    pub web_after: Option<Ip>,
    pub web_ready: Option<Ip>,
    pub ui: Ui,
    pub width: i32,
    pub height: i32,
    pub scale: f32,
    pub frame: Frame,
    pub drag: bool,
    baseline: Option<Devices>,
    rx: Option<Receiver<Update>>,
    stop: Stop,
    started: Instant,
    expires: Instant,
    resolving: BTreeMap<Ip, Option<Mac>>,
    queue: Sender<Lookup>,
    answers: Receiver<(Ip, String)>,
    return_to: Sender<(Ip, String)>,
}
impl App {
    pub fn new(resolve: fn(Ip) -> String) -> Self {
        let (queue, queries) = mpsc::channel::<Lookup>();
        let queries = Arc::new(Mutex::new(queries));
        for _ in 0..6 {
            let queries = queries.clone();
            let _ = thread::Builder::new()
                .name("Name".into())
                .spawn(move || loop {
                    let job = queries.lock().unwrap().recv();
                    let Ok(job) = job else { break };
                    if job.stop.load(Relaxed) {
                        continue;
                    }
                    let s = resolve(job.ip);
                    let _ = job.reply.send((job.ip, s));
                });
        }
        let (return_to, answers) = mpsc::channel();
        Self {
            ui: Ui::default(),
            client: None,
            worker: None,
            web_after: None,
            web_ready: None,
            width: 1360,
            height: 820,
            scale: 1.,
            frame: Frame::default(),
            drag: false,
            baseline: None,
            rx: None,
            stop: Arc::new(AtomicBool::new(false)),
            started: Instant::now(),
            expires: Instant::now(),
            resolving: BTreeMap::new(),
            queue,
            return_to,
            answers,
        }
    }
    pub fn note(&mut self, s: &str) {
        self.expires = Instant::now() + Duration::from_secs(3);
        self.ui.note = s.into()
    }
    fn discard_replies(&mut self) {
        (self.return_to, self.answers) = mpsc::channel();
        self.resolving.clear();
        self.ui.pending = 0;
    }
    pub fn clear_names(&mut self) {
        self.stop.store(true, Relaxed);
        self.stop = Arc::new(AtomicBool::new(false));
        self.discard_replies();
    }
    pub fn choose(&mut self, a: Option<Adapter>, devices: Vec<Device>) {
        self.clear_names();
        self.baseline = None;
        self.worker = None;
        self.web_after = None;
        self.web_ready = None;
        self.rx = None;
        self.ui = Ui {
            adapter: a,
            profile: self.ui.profile,
            compact: self.ui.compact,
            map: self.ui.map,
            dns: self.ui.dns,
            thorough: self.ui.thorough,
            ..Ui::default()
        };
        for mut d in devices {
            if d.state != State::Local {
                d.state = State::Cache
            }
            merge(&mut self.ui.view.devices, d, &None)
        }
    }
    pub fn start<N: Network + Send + 'static>(&mut self, net: N, local: Device) {
        if self.ui.busy() {
            return;
        }
        let Some(a) = self.ui.adapter.clone() else {
            return;
        };
        self.clear_names();
        self.ui.detail = None;
        self.web_after = None;
        self.web_ready = None;
        self.started = Instant::now();
        self.ui.phase = Phase::Scanning;
        self.ui.done = 1;
        self.ui.service_done = 0;
        self.ui.service_total = 0;
        self.ui.seconds = 0.;
        self.ui.when.clear();
        self.ui.checked.fill(false);
        self.ui.checked[(a.addr & 255) as usize] = true;
        self.ui.note.clear();
        self.ui.warning = None;
        self.ui.has_previous = self.baseline.is_some();
        let v = &mut self.ui.view;
        v.devices.clear();
        v.offset = 0;
        v.selected = None;
        v.devices.insert(a.addr, local);
        let thorough = self.ui.thorough;
        let stop = self.stop.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        if thread::Builder::new()
            .name("LAN".into())
            .spawn(move || collect(&net, &a, thorough, &stop, &tx))
            .is_err()
        {
            self.fail(msg::NO_WORKER);
        }
    }
    fn fail(&mut self, msg: &'static str) {
        self.rx = None;
        self.ui.phase = Phase::Failed;
        self.ui.warning = Some(Warning::Status(msg));
        self.clear_names()
    }
    pub fn stop_scan(&mut self) {
        if self.worker.is_some() {
            self.stop_services();
            return;
        }
        if self.ui.phase == Phase::Scanning {
            self.ui.phase = Phase::Stopping;
            self.stop.store(true, Relaxed);
            // Drop old DNS replies immediately, including lookups already in flight.
            self.discard_replies();
        }
    }
    fn found(&mut self, d: Device) {
        let i = d.addr;
        merge(&mut self.ui.view.devices, d, &self.baseline);
        let live = &self.ui.view.devices[&i];
        if !self.ui.dns
            || self.stop.load(Relaxed)
            || !matches!(live.state, State::Ping | State::Arp)
        {
            return;
        }
        let Entry::Vacant(slot) = self.resolving.entry(i) else {
            return;
        };
        let lookup = Lookup {
            ip: i,
            stop: self.stop.clone(),
            reply: self.return_to.clone(),
        };
        if self.queue.send(lookup).is_ok() {
            slot.insert(live.mac);
            self.ui.pending += 1;
        }
    }
    fn apply(&mut self, event: Update, now: &str) {
        // A worker can finish and enqueue results just before the user presses stop.
        // Keep the displayed snapshot stable until the terminal event arrives.
        if self.ui.phase == Phase::Stopping {
            if matches!(event, Update::Finish { .. } | Update::Fail(_)) {
                self.rx = None;
                self.ui.phase = Phase::Stopped;
                self.clear_names();
            }
            return;
        }
        match event {
            Update::Checked(i, ms) => {
                self.ui.done += 1;
                self.ui.checked[(i & 255) as usize] = true;
                if let Some(ms) = ms {
                    let mut d = Device::new(
                        i,
                        State::Ping,
                        None,
                        self.ui.adapter.as_ref().and_then(|a| a.gateway) == Some(i),
                    );
                    d.ms = Some(ms);
                    self.found(d);
                }
            }
            Update::Found(d) => self.found(d),
            Update::Fail(s) => self.fail(s),
            Update::Warning(s) => self.ui.warning = Some(Warning::Status(s)),
            Update::Finish { cancelled, errors } => {
                self.rx = None;
                if cancelled || self.stop.load(Relaxed) {
                    self.ui.phase = Phase::Stopped;
                    self.clear_names();
                } else {
                    self.ui.phase = Phase::Finished;
                    self.ui.when = now.into();
                    if errors > 0 {
                        self.ui.warning = Some(Warning::Incomplete(errors));
                    } else if self.ui.warning.is_none() {
                        self.baseline = Some(self.ui.view.devices.clone())
                    }
                    if self.ui.profile != Profile::Off {
                        self.begin_services(Task::Batch, self.ui.profile, false)
                    }
                }
            }
        }
    }
    pub fn tick(&mut self, now: &str) -> bool {
        let mut dirty = self.ui.busy();
        let mut changed = false;
        if !self.ui.note.is_empty() && Instant::now() >= self.expires {
            self.ui.note.clear();
            dirty = true;
        }
        if self.ui.scanning() {
            self.ui.seconds = self.started.elapsed().as_secs_f32()
        }
        while let Some(rx) = &self.rx {
            match rx.try_recv() {
                Ok(event) => {
                    self.apply(event, now);
                    changed = true
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.apply(Update::Fail(msg::INTERRUPTED), now);
                    changed = true;
                    break;
                }
                Err(mpsc::TryRecvError::Empty) => break,
            }
        }
        while let Ok((i, name)) = self.answers.try_recv() {
            if let Some(d) = self.ui.view.devices.get_mut(&i) {
                // A later neighbor snapshot can replace a cached MAC during
                // the same scan. Don't attach its predecessor's DNS answer.
                if self
                    .resolving
                    .get(&i)
                    .is_some_and(|mac| mac.is_none() || *mac == d.mac)
                {
                    d.name = name;
                }
            }
            self.ui.pending = self.ui.pending.saturating_sub(1);
            changed = true;
        }
        changed |= self.poll_services();
        if changed {
            self.reconcile_filter();
        }
        dirty || changed
    }
    // Live data may remove rows (e.g. a cache entry becomes active or a name
    // arrives). A hidden selection must never remain a keyboard action target.
    pub(crate) fn reconcile_filter(&mut self) {
        let cap = self.layout().capacity();
        let v = &mut self.ui.view;
        if (v.query.is_empty() && v.filter == Filter::All)
            || (v.offset == 0
                && v.selected.is_none()
                && self.web_after.is_none()
                && self.web_ready.is_none())
        {
            return;
        }
        let ids = v.visible();
        v.offset = v.offset.min(ids.len().saturating_sub(cap));
        v.selected = v.selected.filter(|i| ids.contains(i));
        if self.ui.detail.is_none() {
            self.web_after = self.web_after.filter(|i| ids.contains(i));
            self.web_ready = self.web_ready.filter(|i| ids.contains(i));
        }
    }
    pub fn layout(&self) -> Layout {
        self.ui.layout(self.width, self.height)
    }
    /// Keep a visible selection at the same screen position when translated
    /// status or fallback names change the ordering of a sorted list.
    pub fn switch_language(&mut self, change: impl FnOnce() -> bool) {
        let cap = self.layout().capacity();
        let v = &self.ui.view;
        let anchor = v.selected.and_then(|id| {
            let k = v.visible().iter().position(|&i| i == id)?;
            let row = k.checked_sub(v.offset)?;
            (row < cap).then_some((id, row))
        });
        let saved = change();
        self.ui.hover = Action::None;
        self.ui.note.clear();
        self.reconcile_filter();
        if let Some((id, row)) = anchor {
            let visible = self.ui.view.visible();
            if let Some(k) = visible.iter().position(|&i| i == id) {
                self.ui.view.offset = k.saturating_sub(row).min(visible.len().saturating_sub(cap));
            }
        }
        if !saved {
            self.note(crate::i18n::tr(
                "Sprache für diese Sitzung geändert. Speichern fehlgeschlagen.",
                "Language changed for this session. Could not save the preference.",
            ));
        }
    }
    pub fn toggle_layout(&mut self, act: Action) {
        let old = self.layout().capacity();
        match act {
            Action::Density => self.ui.compact = !self.ui.compact,
            Action::ToggleMap => self.ui.map = !self.ui.map,
            _ => return,
        }
        self.ui.hover = Action::None;
        self.reflow(old);
    }
    pub fn resize_view(&mut self, width: i32, height: i32) {
        let old = self.layout().capacity();
        self.width = width;
        self.height = height;
        self.reflow(old);
        if self.ui.detail.is_some() {
            self.detail_scroll(0)
        }
    }
    // A selected row stays in view on resize unless the user already scrolled away from it.
    fn reflow(&mut self, old: usize) {
        let cap = self.layout().capacity();
        let v = &mut self.ui.view;
        let ids = v.visible();
        v.offset = v.offset.min(ids.len().saturating_sub(old));
        if let Some(k) = v.selected.and_then(|ip| ids.iter().position(|&x| x == ip)) {
            if (v.offset..v.offset + old).contains(&k) && k >= v.offset + cap {
                v.offset = k + 1 - cap
            }
        }
        v.offset = v.offset.min(ids.len().saturating_sub(cap));
    }
    pub fn scroll(&mut self, delta: i32) {
        if self.ui.detail.is_some() {
            self.detail_scroll(delta);
            return;
        }
        let cap = self.layout().capacity();
        let v = &mut self.ui.view;
        v.offset = v
            .offset
            .saturating_add_signed(delta as isize)
            .min(v.visible().len().saturating_sub(cap))
    }
    pub fn scroll_to(&mut self, y: i32) {
        let r = self.layout().bar();
        let cap = self.layout().capacity();
        let v = &mut self.ui.view;
        let len = v.visible().len();
        if len <= cap {
            return;
        }
        let thumb = (r.3 * cap as i32 / len as i32).max(25);
        v.offset = ((y - r.1 - thumb / 2) as f32 / (r.3 - thumb).max(1) as f32 * (len - cap) as f32)
            .round()
            .clamp(0., (len - cap) as f32) as usize;
    }
    pub fn select(&mut self, i: Ip) {
        let cap = self.layout().capacity();
        let v = &mut self.ui.view;
        if let Some(k) = v.visible().iter().position(|&x| x == i) {
            self.web_after = self.web_after.filter(|&target| target == i);
            self.web_ready = self.web_ready.filter(|&target| target == i);
            v.selected = Some(i);
            if k < v.offset {
                v.offset = k
            } else if k >= v.offset + cap {
                v.offset = k + 1 - cap
            }
        }
    }
    pub fn navigate(&mut self, dir: i32) {
        let v = &self.ui.view;
        let all = v.visible();
        if all.is_empty() {
            return;
        }
        let p = v
            .selected
            .and_then(|sel| all.iter().position(|&i| i == sel));
        let k = match p {
            _ if dir >= 1000 => all.len() - 1,
            _ if dir <= -1000 => 0,
            Some(k) => k.saturating_add_signed(dir as isize),
            None => v.offset,
        }
        .min(all.len() - 1);
        self.select(all[k])
    }
    fn reset_selection(&mut self) {
        self.ui.view.offset = 0;
        self.ui.view.selected = None;
        self.web_after = None;
        self.web_ready = None;
    }
    pub fn sort(&mut self, col: Column) {
        let v = &mut self.ui.view;
        v.descending = v.sort == col && !v.descending;
        v.sort = col;
        self.reset_selection();
    }
    pub fn filter(&mut self, which: Filter) {
        self.ui.view.filter = which;
        self.reset_selection();
    }
    pub fn search(&mut self, s: String) {
        self.ui.view.query = s.trim().to_lowercase();
        self.reset_selection();
    }
}
impl Drop for App {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn app() -> App {
        let mut app = App::new(|_| "host".into());
        let a = Adapter {
            index: 1,
            name: "Test".into(),
            addr: 0x0a000005,
            prefix: 24,
            gateway: None,
            mac: None,
            wifi: false,
            metric: 2,
        };
        let d = Device::new(a.addr, State::Local, None, false);
        app.choose(Some(a), vec![d]);
        app
    }
    #[test]
    fn cancelled_scan_does_not_replace_baseline() {
        let mut a = app();
        a.ui.dns = false;
        a.apply(Update::Checked(2, Some(3)), "");
        a.apply(
            Update::Finish {
                cancelled: false,
                errors: 0,
            },
            "12:00",
        );
        a.apply(Update::Checked(3, Some(0)), "");
        a.apply(
            Update::Finish {
                cancelled: true,
                errors: 0,
            },
            "",
        );
        assert!(!a.baseline.as_ref().unwrap().contains_key(&3));
        a.apply(Update::Checked(3, Some(4)), "");
        assert!(a.ui.view.devices[&3].fresh);
        a.apply(Update::Checked(2, Some(4)), "");
        assert!(!a.ui.view.devices[&2].fresh);
    }
    #[test]
    fn old_dns_is_discarded() {
        let mut a = app();
        let old = a.return_to.clone();
        a.clear_names();
        assert!(old.send((1, "old".into())).is_err());
        a.apply(Update::Checked(6, Some(3)), "");
        a.apply(Update::Checked(6, Some(5)), "");
        assert_eq!(a.ui.pending, 1);
        let deadline = Instant::now() + Duration::from_secs(2);
        while a.ui.pending > 0 && Instant::now() < deadline {
            thread::yield_now();
            a.tick("");
        }
        assert_eq!(a.ui.view.devices[&6].name, "host");
    }
    #[test]
    fn late_dns_reply_must_not_follow_a_changed_mac() {
        let mut a = app();
        let i = a.ui.adapter.as_ref().unwrap().addr + 1;
        a.resolving.insert(i, Some([4; 6]));
        a.ui.pending = 1;
        a.found(Device::new(i, State::Arp, Some([8; 6]), false));
        a.return_to.send((i, "previous-device".into())).unwrap();
        a.tick("");
        assert_eq!(a.ui.pending, 0);
        assert!(a.ui.view.devices[&i].name.is_empty());
    }
    #[test]
    fn stopping_discards_queued_results_and_late_dns() {
        let mut a = app();
        a.ui.phase = Phase::Scanning;
        let (tx, rx) = mpsc::channel();
        a.rx = Some(rx);
        let dns = a.return_to.clone();
        let here = a.ui.adapter.as_ref().unwrap().addr;
        let other = here + 1;
        tx.send(Update::Checked(other, Some(12))).unwrap();
        dns.send((here, "stale".into())).unwrap();
        a.stop_scan();
        assert!(a.tick(""));
        assert_eq!(a.ui.phase, Phase::Stopping);
        assert!(!a.ui.view.devices.contains_key(&other));
        assert_eq!(a.ui.view.devices[&here].name, "");
        assert!(dns.send((here, "late".into())).is_err());
        tx.send(Update::Finish {
            cancelled: false,
            errors: 0,
        })
        .unwrap();
        a.tick("");
        assert_eq!(a.ui.phase, Phase::Stopped);
        assert!(!a.ui.busy() && a.rx.is_none() && a.baseline.is_none());
    }
    #[test]
    fn stop_during_worker_disconnect_returns_to_idle() {
        let mut a = app();
        let (tx, rx) = mpsc::channel();
        a.rx = Some(rx);
        a.ui.phase = Phase::Scanning;
        a.stop_scan();
        drop(tx);
        assert!(a.tick(""));
        assert_eq!(a.ui.phase, Phase::Stopped);
        assert!(a.rx.is_none());
    }
    #[test]
    fn live_cache_update_removes_keyboard_target_and_clamps_scroll() {
        let mut a = app();
        a.ui.dns = false;
        a.filter(Filter::Cache);
        let here = a.ui.adapter.as_ref().unwrap().addr;
        for i in 1..=35 {
            a.found(Device::new(here + i, State::Cache, None, false));
        }
        a.select(here + 35);
        let initial = a.ui.view.offset;
        assert!(initial > 0);
        let (tx, rx) = mpsc::channel();
        a.rx = Some(rx);
        tx.send(Update::Checked(here + 35, Some(3))).unwrap();
        a.tick("");
        assert_eq!(a.ui.view.selected, None);
        assert_eq!(a.ui.view.offset, initial - 1);
    }
    #[test]
    fn selection_stays_visible() {
        let mut a = app();
        a.ui.dns = false;
        for i in 1..100 {
            a.apply(Update::Checked(i, Some(1)), "");
        }
        a.select(90);
        assert_eq!(a.ui.view.offset, 90 - a.layout().capacity());
        a.navigate(1);
        assert_eq!(a.ui.view.selected, Some(91));
        a.scroll(-100);
        assert_eq!(a.ui.view.offset, 0);
        a.sort(Column::Address);
        assert!(a.ui.view.descending);
        a.filter(Filter::Cache);
        assert!(a.ui.view.visible().is_empty())
    }

    #[test]
    fn layout_switch_and_resize_keep_the_selected_row_in_view() {
        let mut a = app();
        a.ui.dns = false;
        for i in 1..110 {
            a.apply(Update::Checked(i, Some(1)), "");
        }
        a.resize_view(1916, 997);
        a.select(90);
        for (w, h) in [
            (1916, 997),
            (1250, 720),
            (850, 510),
            (1260, 650),
            (1366, 706),
            (1916, 997),
        ] {
            a.resize_view(w, h);
            for act in [
                Action::Density,
                Action::ToggleMap,
                Action::Density,
                Action::ToggleMap,
            ] {
                a.toggle_layout(act);
                assert_eq!(a.ui.view.selected, Some(90));
                let rows = a.ui.build(w, h);
                assert!(rows.areas.iter().any(|x| x.1 == Action::Row(90)));
            }
        }
        a.scroll(-100);
        a.toggle_layout(Action::Density);
        assert_eq!(a.ui.view.offset, 0);
        a.toggle_layout(Action::ToggleMap);
        a.choose(None, vec![]);
        assert!(!a.ui.compact && !a.ui.map);
    }
}

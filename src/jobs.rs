use crate::i18n::messages as msg;
use crate::{app::App, model::*, services::*, ui::*};
use std::sync::{atomic::Ordering::Relaxed, mpsc::TryRecvError};

impl App {
    pub fn ready_target(&self, i: Ip) -> bool {
        self.ui
            .adapter
            .as_ref()
            .is_some_and(|a| a.range().is_some_and(|r| r.has(i)))
            && self
                .ui
                .view
                .devices
                .get(&i)
                .is_some_and(|d| d.state != State::Cache)
            && self.ui.phase != Phase::Failed
    }
    pub fn begin_services(&mut self, job: Task, p: Profile, activate: bool) {
        if self.ui.busy() {
            self.note(msg::BUSY);
            return;
        }
        let Some(client) = self.client.clone() else {
            return;
        };
        let Some(ad) = self.ui.adapter.clone() else {
            return;
        };
        if !matches!(job, Task::Listeners(_)) && p == Profile::Off {
            return;
        }
        let ips: Vec<_> = match job {
            Task::Batch => self
                .ui
                .view
                .devices
                .keys()
                .copied()
                .filter(|&i| self.ready_target(i))
                .collect(),
            Task::Single(i) | Task::Listeners(i) if self.ready_target(i) => vec![i],
            _ => {
                self.note(msg::RESCAN);
                return;
            }
        };
        if ips.is_empty() {
            return;
        }
        let worker = match Worker::launch(client, ad, job, ips.clone(), p, self.ui.thorough) {
            Ok(w) => w,
            Err(s) => {
                self.note(s);
                return;
            }
        };
        self.ui.note.clear();
        self.ui.service_total = ips.len() * p.targets().len();
        self.ui.service_done = 0;
        self.ui.task = Some(job);
        self.worker = Some(worker);
        self.web_after = None;
        self.web_ready = None;
        if let Task::Listeners(i) = job {
            self.ui.detail = Some(Detail {
                ip: i,
                page: Page::Loading,
                offset: 0,
            });
        } else {
            for i in ips {
                let d = self.ui.view.devices.get_mut(&i).unwrap();
                if activate && p == Profile::Web && d.report.profile != Profile::Off {
                    for &port in p.targets() {
                        if d.report.results.iter().any(|&(n, _)| n == port) {
                            d.report.update(port, Check::Pending)
                        } else {
                            d.report.results.push((port, Check::Pending))
                        }
                    }
                } else {
                    d.report = Report::init(p)
                }
                if activate {
                    self.web_after = Some(i)
                }
            }
            if let Task::Single(i) = job {
                if !activate {
                    self.ui.detail = Some(Detail::profile(i));
                }
            }
            self.reconcile_filter();
        }
    }
    pub fn stop_services(&mut self) {
        if let Some(worker) = &self.worker {
            worker.stop.store(true, Relaxed);
            self.web_after = None;
            self.web_ready = None;
            self.note(msg::STOPPING_PORTS);
        }
    }
    fn finish_services(&mut self, err: Option<&'static str>) {
        let task = self.ui.task.take();
        self.worker = None;
        if let Some(msg) = err {
            self.web_after = None;
            self.web_ready = None;
            for d in self.ui.view.devices.values_mut() {
                d.report.cancel()
            }
            if let Some(detail) = self.ui.detail.as_mut() {
                if let Some(Task::Listeners(i)) = task {
                    if i == detail.ip {
                        detail.page = Page::Error(msg);
                    }
                }
            }
            self.note(msg);
            return;
        }
        if let Some(i) = self.web_after.take() {
            if self
                .ui
                .view
                .devices
                .get(&i)
                .is_some_and(|d| d.report.url(i, None).is_some())
            {
                self.web_ready = Some(i);
            } else {
                self.ui.detail = Some(Detail::profile(i));
                self.note(msg::WEB_UNAVAILABLE);
            }
        } else if matches!(task, Some(Task::Batch | Task::Single(_))) {
            self.note(if matches!(task, Some(Task::Single(_))) {
                msg::PORTS_DONE
            } else {
                msg::BATCH_DONE
            });
        }
    }
    pub fn poll_services(&mut self) -> bool {
        if self.worker.is_none() {
            return false;
        }
        let mut dirty = false;
        while let Some(w) = &self.worker {
            let cancel = w.stop.load(Relaxed);
            let event = match w.inbox.try_recv() {
                Ok(e) => e,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.finish_services(Some(if cancel {
                        msg::PORTS_CANCELLED
                    } else {
                        msg::PORTS_INTERRUPTED
                    }));
                    return true;
                }
            };
            dirty = true;
            match event {
                Event::Failed(s) => {
                    // The worker found a changed adapter. Even completed results
                    // and a queued browser action may now refer to another LAN.
                    self.finish_services(Some(s));
                    self.ui.phase = Phase::Failed;
                    self.ui.warning = Some(crate::i18n::Warning::Status(s));
                    self.clear_names();
                    for d in self.ui.view.devices.values_mut() {
                        d.report = Report::default();
                    }
                    if let Some(detail) = &mut self.ui.detail {
                        detail.page = Page::Error(s);
                        detail.offset = 0;
                    }
                }
                Event::Done if cancel => self.finish_services(Some(msg::PORTS_CANCELLED)),
                _ if cancel => continue,
                Event::Port(i, p, state) => {
                    if let Some(d) = self.ui.view.devices.get_mut(&i) {
                        d.report.update(p, state)
                    }
                    self.ui.service_done += 1;
                }
                Event::Table(i, result) => {
                    if let Some(d) = self.ui.detail.as_mut().filter(|d| d.ip == i) {
                        d.page = match result {
                            Ok(rows) => Page::Table(rows),
                            Err(s) => Page::Error(s),
                        };
                    }
                }
                Event::Done => self.finish_services(None),
            }
        }
        dirty
    }
    pub fn detail_scroll(&mut self, n: i32) {
        let cap = detail_capacity(self.height);
        if let Some(det) = &mut self.ui.detail {
            if let Some(d) = self.ui.view.devices.get(&det.ip) {
                det.offset = det
                    .offset
                    .saturating_add_signed(n as isize)
                    .min(det.len(&d.report).saturating_sub(cap));
            }
        }
    }
    pub fn csv_data(&self) -> Option<String> {
        if let Some(detail) = &self.ui.detail {
            return detail.csv(&self.ui.view.devices.get(&detail.ip)?.report);
        }
        (!self.ui.view.visible().is_empty()).then(|| self.ui.view.csv())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        atomic::AtomicBool,
        mpsc::{self, Sender},
        Arc,
    };

    const HOST: Ip = 0xc0a80201;
    fn waiting() -> (App, Sender<Event>) {
        let mut a = App::new(|_| String::new());
        let adapter = Adapter {
            index: 1,
            name: String::new(),
            addr: HOST + 4,
            prefix: 24,
            gateway: Some(HOST),
            mac: None,
            wifi: false,
            metric: 0,
        };
        a.choose(Some(adapter), vec![]);
        a.ui.phase = Phase::Finished;
        for i in [HOST, HOST + 1] {
            let mut d = Device::new(i, State::Ping, None, false);
            d.report = Report::init(Profile::Web);
            a.ui.view.devices.insert(i, d);
        }
        let (tx, inbox) = mpsc::channel();
        a.worker = Some(Worker {
            inbox,
            stop: Arc::new(AtomicBool::new(false)),
        });
        a.ui.task = Some(Task::Batch);
        a.select(HOST);
        a.web_after = Some(HOST);
        (a, tx)
    }
    fn complete(a: &mut App, tx: Sender<Event>) {
        for i in [HOST, HOST + 1] {
            tx.send(Event::Port(i, 443, Check::Open)).unwrap();
            tx.send(Event::Port(i, 80, Check::Rejected)).unwrap();
        }
        tx.send(Event::Done).unwrap();
        a.tick("");
        assert!(!a.ui.busy());
    }
    #[test]
    fn changing_selection_or_filter_cancels_pending_browser_action() {
        for n in 0..4 {
            let (mut a, tx) = waiting();
            match n {
                0 => a.select(HOST + 1),
                1 => a.filter(Filter::Cache),
                2 => a.search("another".into()),
                _ => a.sort(Column::Name),
            }
            complete(&mut a, tx);
            assert!(a.web_ready.is_none() && a.web_after.is_none());
            assert!(a.ui.detail.is_none());
        }
    }
    #[test]
    fn reselecting_same_device_keeps_pending_browser_action() {
        let (mut a, tx) = waiting();
        a.select(HOST);
        complete(&mut a, tx);
        assert_eq!(a.web_ready, Some(HOST));
    }
    #[test]
    fn changed_adapter_removes_early_results_and_disables_actions() {
        let (mut a, tx) = waiting();
        tx.send(Event::Port(HOST, 443, Check::Open)).unwrap();
        a.tick("");
        assert!(a.ui.view.devices[&HOST].report.has(443));
        tx.send(Event::Failed("Adapter geändert.")).unwrap();
        a.tick("");
        assert_eq!(a.ui.phase, Phase::Failed);
        assert!(!a.ui.busy() && !a.ready_target(HOST));
        assert!(a
            .ui
            .view
            .devices
            .values()
            .all(|d| d.report.results.is_empty()));
        assert!(a.web_ready.is_none() && a.web_after.is_none());
        assert!(a.ui.warning.is_some());
    }
    #[test]
    fn disconnected_service_worker_clears_busy_state_without_network_error() {
        let (mut a, tx) = waiting();
        drop(tx);
        assert!(a.tick(""));
        assert!(!a.ui.busy());
        assert!(a.web_ready.is_none() && a.web_after.is_none());
        assert_eq!(a.ui.phase, Phase::Finished);
        assert!(a.ui.view.devices.values().all(|d| !d.report.pending()));
        assert!(a.ui.note.contains("unerwartet"));
    }
}

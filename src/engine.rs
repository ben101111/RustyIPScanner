use crate::i18n::messages as msg;
use crate::model::*;
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
    mpsc::Sender,
    Arc,
};
use std::thread;
pub type Stop = Arc<AtomicBool>;
pub enum Update {
    Found(Device),
    Checked(Ip, Option<u32>),
    Warning(&'static str),
    Finish { cancelled: bool, errors: usize },
    Fail(&'static str),
}
pub trait Echo {
    fn check(&self, adapter: &Adapter, addr: Ip, timeout: u32) -> Result<Option<u32>, ()>;
}
pub trait Network: Sync {
    type Handle: Echo;
    fn online(&self, a: &Adapter) -> bool;
    fn neighbors(&self, a: &Adapter) -> Result<Vec<Device>, ()>;
    fn open(&self) -> Option<Self::Handle>;
}
pub fn collect<N: Network>(
    net: &N,
    adapter: &Adapter,
    thorough: bool,
    stop: &Stop,
    tx: &Sender<Update>,
) {
    let errors = AtomicUsize::new(0);
    let cancelled = || {
        if stop.load(Relaxed) {
            let _ = tx.send(Update::Finish {
                cancelled: true,
                errors: errors.load(Relaxed),
            });
            return true;
        }
        false
    };
    if cancelled() {
        return;
    }
    let Some(r) = adapter.range() else {
        let _ = tx.send(Update::Fail(msg::INVALID_NETWORK));
        return;
    };
    if !net.online(adapter) {
        let _ = tx.send(Update::Fail(msg::ADAPTER_CHANGED));
        return;
    }
    let snapshot = |initial: bool| match net.neighbors(adapter) {
        Ok(rows) => {
            for mut d in rows {
                if stop.load(Relaxed) {
                    break;
                }
                if initial {
                    d.state = State::Cache;
                }
                if r.has(d.addr) && d.addr != adapter.addr {
                    let _ = tx.send(Update::Found(d));
                }
            }
        }
        Err(_) => {
            let _ = tx.send(Update::Warning(msg::ARP_UNAVAILABLE));
        }
    };
    if cancelled() {
        return;
    }
    snapshot(true);
    if cancelled() {
        return;
    }
    let mut targets: Vec<Ip> = (r.start..=r.end).filter(|i| *i != adapter.addr).collect();
    if let Some(i) = targets.iter().position(|&i| Some(i) == adapter.gateway) {
        targets.swap(0, i)
    }
    let cursor = AtomicUsize::new(0);
    let worker = || {
        if stop.load(Relaxed) {
            return;
        }
        let Some(handle) = net.open() else { return };
        while !stop.load(Relaxed) {
            let Some(&addr) = targets.get(cursor.fetch_add(1, Relaxed)) else {
                break;
            };
            let Ok(result) = handle.check(adapter, addr, if thorough { 900 } else { 240 }) else {
                errors.fetch_add(1, Relaxed);
                continue;
            };
            if stop.load(Relaxed) || tx.send(Update::Checked(addr, result)).is_err() {
                break;
            }
        }
    };
    thread::scope(|s| {
        for _ in 1..targets.len().min(24) {
            if stop.load(Relaxed) {
                break;
            }
            if thread::Builder::new()
                .stack_size(384 * 1024)
                .spawn_scoped(s, worker)
                .is_err()
            {
                break;
            }
        }
        worker();
    });
    let errors = errors.load(Relaxed);
    if cancelled() {
        return;
    }
    if cursor.load(Relaxed) == 0 || errors == targets.len() {
        let _ = tx.send(Update::Fail(msg::ICMP_UNAVAILABLE));
        return;
    }
    if !net.online(adapter) {
        let _ = tx.send(Update::Fail(msg::NETWORK_CHANGED));
        return;
    }
    if cancelled() {
        return;
    }
    snapshot(false);
    let _ = tx.send(Update::Finish {
        cancelled: stop.load(Relaxed),
        errors,
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{mpsc, Mutex};
    struct Mock {
        calls: Mutex<Vec<Ip>>,
        up: bool,
    }
    impl Echo for &Mock {
        fn check(&self, a: &Adapter, addr: Ip, t: u32) -> Result<Option<u32>, ()> {
            assert!(a.range().unwrap().has(addr));
            assert_ne!(addr, a.addr);
            assert!(t == 240 || t == 900);
            self.calls.lock().unwrap().push(addr);
            Ok(addr.is_multiple_of(4).then_some(1))
        }
    }
    impl<'a> Network for &'a Mock {
        type Handle = &'a Mock;
        fn online(&self, _: &Adapter) -> bool {
            self.up
        }
        fn open(&self) -> Option<Self::Handle> {
            Some(*self)
        }
        fn neighbors(&self, _: &Adapter) -> Result<Vec<Device>, ()> {
            Ok(vec![Device::new(0x7f000001, State::Cache, None, false)])
        }
    }
    fn run(up: bool, cancel: bool) -> (Vec<Ip>, Vec<Update>) {
        let a = Adapter {
            addr: 0xc0a80111,
            index: 1,
            name: String::new(),
            prefix: 24,
            gateway: Some(0xc0a80101),
            mac: None,
            wifi: false,
            metric: 1,
        };
        let m = Mock {
            calls: Mutex::new(vec![]),
            up,
        };
        let (tx, rx) = mpsc::channel();
        collect(&&m, &a, false, &Arc::new(AtomicBool::new(cancel)), &tx);
        let mut v = m.calls.into_inner().unwrap();
        v.sort();
        (v, rx.try_iter().collect())
    }
    #[test]
    fn every_target_once() {
        let (v, events) = run(true, false);
        assert_eq!(
            v,
            (0xc0a80101..=0xc0a801fe)
                .filter(|i| *i != 0xc0a80111)
                .collect::<Vec<_>>()
        );
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, Update::Checked(_, Some(1))))
                .count(),
            63
        );
        assert_eq!(events.len(), 254);
        assert!(matches!(
            events.last(),
            Some(Update::Finish {
                cancelled: false,
                errors: 0
            })
        ));
    }
    #[test]
    fn stop_before_work() {
        for connected in [true, false] {
            let (v, e) = run(connected, true);
            assert!(v.is_empty());
            assert!(matches!(
                e.as_slice(),
                [Update::Finish {
                    cancelled: true,
                    errors: 0
                }]
            ))
        }
    }
    #[test]
    fn disconnected() {
        let (v, e) = run(false, false);
        assert!(v.is_empty());
        assert!(matches!(e.last(), Some(Update::Fail(_))))
    }
}

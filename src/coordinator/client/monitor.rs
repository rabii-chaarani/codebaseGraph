use super::*;
pub(super) fn monitor_route(weak: Weak<ClientInner>, stop: Arc<AtomicBool>) {
    monitor_route_with_probe(weak, stop, |_| {});
}

pub(in crate::coordinator) enum MonitorPhase {
    BeforeWait,
    Observed,
}
pub(in crate::coordinator) fn monitor_route_with_probe<P: FnMut(MonitorPhase)>(
    weak: Weak<ClientInner>,
    stop: Arc<AtomicBool>,
    mut probe: P,
) {
    loop {
        if finished(&weak, &stop) {
            return;
        }
        probe(MonitorPhase::BeforeWait);
        thread::sleep(MONITOR_INTERVAL);
        {
            let Some(inner) = weak.upgrade() else {
                return;
            };
            if stop.load(Ordering::Acquire) {
                return;
            }
            observation::observe(&inner);
            probe(MonitorPhase::Observed);
        } // All iteration strong references, including a temporary client, end.
          // A final self-drop can set stop during that destruction. Check the
          // independent token/Weak only AFTER it, before another sleep or work.
        if finished(&weak, &stop) {
            return;
        }
    }
}
pub(super) fn finished(weak: &Weak<ClientInner>, stop: &AtomicBool) -> bool {
    stop.load(Ordering::Acquire) || weak.strong_count() == 0
}

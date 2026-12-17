use super::*;
impl Supervision {
    pub(super) fn announce(d: &BuildDescriptorV2, owner_gone: &AtomicBool) -> Self {
        let mut supervision_error = before_ready_barrier(d, owner_gone).err();
        let cancelled = owner_gone.load(Ordering::Acquire);
        if !cancelled && supervision_error.is_none() {
            if let Err(e) = write_json(&d.lifecycle_dir.join("ready.json"), d) {
                supervision_error = Some(e);
            }
        }

        Self {
            started: false,
            high_water: 0,
            supervision_error,
            cancelled,
        }
    }
}
impl Supervision {
    pub(super) fn stopped(&self) -> bool {
        self.cancelled || self.supervision_error.is_some()
    }
}

use super::*;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Mutex,
};
type FaultCut = (FileIdentity, BackupFault, u64, bool);
static CUTS: Mutex<[Option<FaultCut>; 8]> = Mutex::new([None; 8]);
static NEXT: AtomicU64 = AtomicU64::new(1);
pub(crate) struct BackupFaultGuard {
    slot: usize,
    nonce: u64,
}
impl Drop for BackupFaultGuard {
    fn drop(&mut self) {
        let mut cuts = CUTS.lock().unwrap();
        if cuts[self.slot].is_some_and(|(_, _, nonce, _)| nonce == self.nonce) {
            cuts[self.slot] = None;
        }
    }
}
impl BackupFaultGuard {
    pub(crate) fn reached(&self) -> bool {
        CUTS.lock().unwrap()[self.slot].is_some_and(|(_, _, nonce, hit)| nonce == self.nonce && hit)
    }
}
pub(crate) fn arm_backup_fault(root: FileIdentity, point: BackupFault) -> BackupFaultGuard {
    let nonce = NEXT.fetch_add(1, Ordering::Relaxed);
    let mut cuts = CUTS.lock().unwrap();
    let slot = cuts
        .iter()
        .position(Option::is_none)
        .expect("backup fixture fault slots");
    cuts[slot] = Some((root, point, nonce, false));
    BackupFaultGuard { slot, nonce }
}
pub(super) fn cut(root: FileIdentity, point: BackupFault) {
    let hit = {
        let mut cuts = CUTS.lock().unwrap();
        if let Some(slot) = cuts
            .iter()
            .position(|cut| cut.is_some_and(|(r, p, _, hit)| r == root && p == point && !hit))
        {
            cuts[slot].as_mut().unwrap().3 = true;
            true
        } else {
            false
        }
    };
    if hit {
        panic!("fixture backup restore cut: {point:?}");
    }
}

impl BackupFault {
    pub(in crate::storage::maintenance::collection::backup) fn cut(self, root: FileIdentity) {
        cut(root, self)
    }
}

use super::*;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Mutex,
};
#[derive(Clone, Copy)]
struct Armed {
    root: locks::FileIdentity,
    point: CandidateFault,
    nonce: u64,
    hit: bool,
    cancelled: bool,
}
static ARMED: Mutex<[Option<Armed>; 8]> = Mutex::new([None; 8]);
static NEXT: AtomicU64 = AtomicU64::new(1);
pub(crate) struct CandidateFaultGuard {
    slot: usize,
    nonce: u64,
}
impl CandidateFaultGuard {
    pub(crate) fn cancelled(&self) -> bool {
        ARMED
            .lock()
            .ok()
            .and_then(|a| a[self.slot])
            .is_some_and(|a| a.nonce == self.nonce && a.cancelled)
    }
    pub(crate) fn reached(&self) -> bool {
        ARMED
            .lock()
            .ok()
            .and_then(|a| a[self.slot])
            .is_some_and(|a| a.nonce == self.nonce && a.hit)
    }
}
impl Drop for CandidateFaultGuard {
    fn drop(&mut self) {
        if let Ok(mut slots) = ARMED.lock() {
            if slots[self.slot].is_some_and(|a| a.nonce == self.nonce) {
                slots[self.slot] = None;
            }
        }
    }
}
pub(crate) fn arm_candidate_fault(
    root: &std::path::Path,
    point: CandidateFault,
) -> Result<CandidateFaultGuard, CandidateError> {
    let root = locks::path_identity(root).map_err(evidence)?;
    let nonce = NEXT.fetch_add(1, Ordering::Relaxed);
    let mut slots = ARMED.lock().map_err(|_| CandidateError::InvalidEvidence)?;
    if slots.iter().flatten().any(|a| a.root == root) {
        return Err(CandidateError::InvalidEvidence);
    }
    let slot = slots
        .iter()
        .position(Option::is_none)
        .ok_or(CandidateError::ResourceLimit)?;
    slots[slot] = Some(Armed {
        root,
        point,
        nonce,
        hit: false,
        cancelled: false,
    });
    Ok(CandidateFaultGuard { slot, nonce })
}
pub(crate) fn arm_preparation_pause(
    root: &std::path::Path,
) -> Result<CandidateFaultGuard, CandidateError> {
    arm_candidate_fault(root, CandidateFault::DuringPreparation)
}
pub(super) fn preparation_pause(
    root: locks::FileIdentity,
    cancel: &dyn Fn() -> bool,
) -> Result<(), CandidateError> {
    loop {
        let stopped = cancel();
        {
            let mut slots = ARMED.lock().map_err(|_| CandidateError::InvalidEvidence)?;
            let Some(armed) = slots
                .iter_mut()
                .flatten()
                .find(|a| a.root == root && a.point == CandidateFault::DuringPreparation)
            else {
                return Ok(());
            };
            armed.hit = true;
            if stopped {
                armed.cancelled = true;
                return Err(CandidateError::Cancelled);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}
pub(super) fn paused(root: locks::FileIdentity) -> bool {
    ARMED.lock().ok().is_some_and(|slots| {
        slots
            .iter()
            .flatten()
            .any(|a| a.root == root && a.hit && a.point != CandidateFault::DuringPreparation)
    })
}
pub(super) fn reach(root: locks::FileIdentity, point: CandidateFault) -> std::io::Result<()> {
    let mut slots = ARMED.lock().map_err(|_| std::io::ErrorKind::Other)?;
    if let Some(armed) = slots
        .iter_mut()
        .flatten()
        .find(|a| a.root == root && a.point == point && !a.hit)
    {
        armed.hit = true;
        return Err(std::io::ErrorKind::Interrupted.into());
    }
    Ok(())
}

impl CandidateFault {
    pub(super) fn reach(self, root: locks::FileIdentity) -> std::io::Result<()> {
        reach(root, self)
    }
}

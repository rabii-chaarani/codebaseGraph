mod memory;
mod state;
mod visit;

use super::super::{CleanupMemory, RootedDirectory, StagingRowWitness};
use super::{summary::ReplaySummary, ReplayStagingCertificates, StagingIssue};
use state::Replay;

pub(in crate::storage::maintenance::legacy::staging) fn replay_checked<
    R: ReplayStagingCertificates + ?Sized,
>(
    root: &RootedDirectory,
    context: [u8; 32],
    replay: &R,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    emit: &mut dyn FnMut(&StagingRowWitness) -> Result<(), StagingIssue>,
) -> Result<ReplaySummary, StagingIssue> {
    let _floor = memory::reserve(memory)?;
    let mut observed = Replay::new(root, context, memory);
    replay.replay(&mut |event| observed.visit(event, cancel, emit))?;
    if observed.active.is_some() {
        return Err(StagingIssue::Unknown);
    }
    Ok(observed.account.summary())
}

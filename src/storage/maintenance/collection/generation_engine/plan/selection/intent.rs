use super::super::super::proof::advisory::ExactProof;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;
use crate::storage::maintenance::lifecycle::generations::discovery::report::GenerationReport;
use crate::storage::maintenance::{CursorAddress, MaintenanceCursor};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

use super::super::super::work::metadata::prepare_work;
use super::super::super::work::ready::PlannedWork;

mod publish;

pub(super) fn generation_len(address: &CursorAddress) -> usize {
    address.0.iter().position(|byte| *byte == 0).unwrap_or(128)
}

#[inline(never)]
pub(super) fn prepare(
    metadata: MemoryBox<PreparedPrivateMetadata>,
    cursor: MaintenanceCursor,
    address: CursorAddress,
    observed: GenerationReport,
    prepared: &ExactProof,
    source_epoch: u64,
    memory: &CleanupMemory,
) -> PlannedWork {
    let control = publish::control(
        cursor,
        &prepared.encode(),
        address,
        generation_len(&address),
        source_epoch,
    )?;
    let mut work = prepare_work(metadata, &control.encode(), None, false, memory)?;
    work.report.inspected_entries = observed.inspected;
    work.report.unknown = observed.unknown != 0;
    Ok(work)
}

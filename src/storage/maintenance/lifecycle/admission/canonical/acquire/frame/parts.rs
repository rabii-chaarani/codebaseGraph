use crate::storage::maintenance::lifecycle::admission::{
    FixedControlScratch, PreparedCanonical, PreparedEpoch, ReservedBytes, RootOriginBinding,
};

use super::super::verify::Observation;

pub(super) struct Borrowed<'a> {
    pub(super) epoch: &'a PreparedEpoch,
    pub(super) read: &'a mut ReservedBytes,
    pub(super) scratch: &'a mut FixedControlScratch,
    pub(super) origin: RootOriginBinding,
    pub(super) verify: Observation<'a>,
}

pub(super) fn borrow(prepared: &mut PreparedCanonical) -> Borrowed<'_> {
    let verify = Observation {
        repository: &prepared.repository,
        state: &prepared.state,
        binding: &prepared.binding,
        publisher_binding: &prepared.publisher_binding,
        worker_state: &prepared.worker_state,
        locks: &prepared.locks,
        workers: &prepared.workers,
        phases: &prepared.phases,
        direct: prepared.direct,
        directory_scratch: &mut prepared.directory_scratch,
    };
    Borrowed {
        epoch: &prepared.epoch,
        read: &mut prepared.read,
        scratch: &mut prepared.scratch,
        origin: prepared.origin,
        verify,
    }
}

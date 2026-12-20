use super::*;
use crate::storage::locks::{FixedControlScratch, WriterLease};
use crate::storage::maintenance::collection::budget::{CleanupMemory, ReservedBytes};
use crate::storage::maintenance::lifecycle::ownership::canonical_epoch::CanonicalEpochFrame;

pub(super) struct Prepared<'a> {
    frame: CanonicalEpochFrame<'a>,
    read: &'a mut ReservedBytes,
    scratch: &'a mut FixedControlScratch,
    pub(super) memory: &'a CleanupMemory,
}

impl FixedEpochBuffers {
    pub(super) fn prepare<'a>(
        &'a mut self,
        paths: &'a FixedEpochPaths,
        expected: &'a ReferenceEpoch,
    ) -> Prepared<'a> {
        let frame = prepare_canonical_epoch_frame(
            paths.borrow(),
            expected,
            &mut self.prepared,
            &mut self.read,
            &mut self.scratch,
        )
        .unwrap();
        Prepared {
            frame,
            read: &mut self.read,
            scratch: &mut self.scratch,
            memory: &self.memory,
        }
    }
}

impl Prepared<'_> {
    pub(super) fn try_rejected(
        &mut self,
        writer: &WriterLease,
        root: &ArtifactUseLease,
    ) -> Result<CanonicalEpochAdvance, FixedControlError> {
        self.advance(writer, root, &mut epoch_grant(), &mut |_| {
            panic!("not admitted")
        })
    }

    /// Exact private canonical E -> E+1 step, retaining owned exclusive activity
    /// and serial handles through a BORROWED callback. No full Work/closure owner
    /// moves in or drops on error/panic; callers retain their writer/root guards.
    /// No production caller exists until full bounded admission is reviewed.
    pub(super) fn advance(
        &mut self,
        writer: &WriterLease,
        root_use: &ArtifactUseLease,
        grant: &mut MutationGrant,
        apply: &mut impl FnMut(CanonicalEpochAdvance) -> Result<(), FixedControlError>,
    ) -> Result<CanonicalEpochAdvance, FixedControlError> {
        if root_use.identity != self.frame.expected.record.root
            || root_use.reference_activity.is_some()
        {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::GuardMismatch,
            ));
        }
        with_canonical_epoch_handles(
            &self.frame,
            EpochLock::Legacy(writer),
            EpochLock::Legacy(&root_use.lock),
            self.read,
            self.scratch,
            grant,
            0,
            &mut |_, _| Ok(()),
            &mut |advance, _| apply(advance),
        )
    }
}

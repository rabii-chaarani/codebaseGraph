use super::super::super::PrivateMetadataMutation;
use super::super::FixedLockedFile;
use super::{AdmissionError, Apply, MutationGrant, PreparedPrivateMetadata};
use crate::storage::maintenance::lifecycle::controls::RecoveryStep;

pub(super) fn apply(
    prepared: &mut PreparedPrivateMetadata,
    selector: &FixedLockedFile,
    grant: &mut MutationGrant,
    effects: usize,
    apply: &mut Apply<'_>,
) -> Result<(), AdmissionError> {
    let mut mutation = PrivateMetadataMutation {
        origin: prepared.origin,
        selector,
        data: [&prepared.data_files[0], &prepared.data_files[1]],
        stream: &prepared.stream_file,
        stream_len: prepared.stream.stamp.unwrap().len(),
        read: prepared.read.as_mut_slice(),
        committed: prepared.committed,
        remaining_effects: effects,
        usable: true,
        recovery_pending: !matches!(prepared.recovery, RecoveryStep::Committed(_)),
    };
    apply(&mut mutation, grant)?;
    grant.check_time().map_err(Into::into)
}

mod frame;

use super::super::super::super::{admission, io, locks, FixedControlKind, FixedFileStamp};
use super::super::stream::stream_frame;
use super::{ArtifactSlot, CandidateError, RetirementLeaf};

pub(super) fn verify(
    slot: &ArtifactSlot,
    leaf: &RetirementLeaf,
    len: u64,
    cancel: &dyn Fn() -> bool,
) -> Result<(), CandidateError> {
    let file = slot
        .root
        .open_readonly_file(b".publication.stream")
        .map_err(io)?;
    let stamp = FixedFileStamp::capture(&file, FixedControlKind::File).map_err(admission)?;
    let mut offset = 0;
    let mut bytes = [0; 512];
    while offset < len {
        if cancel() {
            return Err(CandidateError::Cancelled);
        }
        locks::read_fixed_range(&file, offset, &mut bytes).map_err(io)?;
        frame::verify(&bytes, slot.metadata.origin_scope(), offset)?;
        offset = offset
            .checked_add(512)
            .ok_or(CandidateError::InvalidEvidence)?;
    }
    stamp.recheck(&file).map_err(admission)?;
    if bytes != stream_frame(leaf) {
        return Err(CandidateError::InvalidEvidence);
    }
    Ok(())
}

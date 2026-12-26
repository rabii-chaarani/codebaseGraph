use super::super::super::{
    admission, io, locks, CandidateError, FixedControlKind, FixedFileStamp, RootedDirectory,
};

pub(in crate::storage::maintenance::collection::candidate) fn stream_frame(
    leaf: &crate::storage::maintenance::collection::journal::RetirementLeaf,
) -> [u8; 512] {
    let mut initial = *leaf;
    initial.stage = crate::storage::maintenance::collection::journal::RetirementStage::AppendIntent;
    initial.stage_generation = 0;
    initial.encode()
}
pub(in crate::storage::maintenance::collection::candidate) fn verify_stream(
    root: &RootedDirectory,
    leaf: &crate::storage::maintenance::collection::journal::RetirementLeaf,
) -> Result<FixedFileStamp, CandidateError> {
    let file = root
        .open_readonly_file(b".publication.stream")
        .map_err(io)?;
    let stamp = FixedFileStamp::capture(&file, FixedControlKind::File).map_err(admission)?;
    let mut frame = [0; 512];
    locks::read_fixed_range(&file, leaf.stream_offset, &mut frame).map_err(io)?;
    if frame != stream_frame(leaf) {
        return Err(CandidateError::InvalidEvidence);
    }
    stamp.recheck(&file).map_err(admission)?;
    Ok(stamp)
}

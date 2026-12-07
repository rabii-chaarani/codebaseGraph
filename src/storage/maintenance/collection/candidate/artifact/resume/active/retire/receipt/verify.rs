use super::super::super::super::super::super::RootedDirectory;
use super::super::super::super::super::super::{evidence, locks, LeafAction};
use super::super::super::super::super::inspect::receipt_digest;
use super::super::super::{FixedFileStamp, Resume};
use super::{CandidateError, Work};
use std::fs::File;

pub(super) fn prepare(
    resumed: Resume<'_>,
    directory: &RootedDirectory,
    stream_stamp: FixedFileStamp,
    file: File,
) -> Result<Option<Work>, CandidateError> {
    if locks::file_identity(&file).map_err(evidence)? != resumed.leaf.receipt {
        return Err(CandidateError::Stale);
    }
    let (digest, stamp) = receipt_digest(directory)?;
    if digest != resumed.leaf.receipt_digest {
        return Err(CandidateError::Stale);
    }
    Ok(Some(resumed.apply_leaf(
        file,
        stamp,
        stream_stamp,
        None,
        LeafAction::UnlinkReceipt,
    )))
}

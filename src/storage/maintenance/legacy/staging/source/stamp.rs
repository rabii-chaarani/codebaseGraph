use super::super::StagingIssue;
use super::File;
use crate::storage::locks::{FixedControlKind, FixedFileStamp};

pub(in crate::storage::maintenance::legacy::staging) fn file_stamp(
    file: &File,
) -> Result<FixedFileStamp, StagingIssue> {
    FixedFileStamp::capture(file, FixedControlKind::File).map_err(|_| StagingIssue::Changed)
}
pub(in crate::storage::maintenance::legacy::staging) fn recheck(
    stamp: FixedFileStamp,
    file: &File,
) -> Result<(), StagingIssue> {
    stamp.recheck(file).map_err(|_| StagingIssue::Changed)
}

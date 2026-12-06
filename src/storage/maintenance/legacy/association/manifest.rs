use super::{fixed, CleanupMemory, LegacyIssue, Span};
use crate::storage::locks::{FixedControlKind, FixedFileStamp};
use std::fs::File;

mod fields;
mod scan;
mod source;

pub(super) fn project_manifest(
    file: &File,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Span, LegacyIssue> {
    let stamp = FixedFileStamp::capture(file, FixedControlKind::File).map_err(fixed)?;
    let fields = source::read(file, stamp.len(), memory, cancel)?;
    stamp.recheck(file).map_err(fixed)?;
    fields.files.ok_or(LegacyIssue::Unknown)
}

mod digest;

use super::super::Facts;
use crate::storage::locks::created_file_nonce;
use crate::storage::locks::{FixedControlKind, FixedFileStamp};
use crate::storage::maintenance::collection::candidate::{admission, io, CandidateError};
use crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts;
use std::fs::File;

pub(super) fn payload_facts(
    held: &mut Option<File>,
    origin: &WorkspaceOriginFacts,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<Facts>, CandidateError> {
    if origin.fifo {
        return Ok(Some(Facts::default()));
    }
    let Some(file) = held.as_mut() else {
        return Ok(Some(Facts::default()));
    };
    let kind = if origin.directory {
        FixedControlKind::Directory
    } else {
        FixedControlKind::File
    };
    let stamp = FixedFileStamp::capture(file, kind).map_err(admission)?;
    if stamp.identity() != origin.binding.output
        || created_file_nonce(file).map_err(io)? != Some(origin.binding.operation)
    {
        return Ok(None);
    }
    let (length, digest) = digest::read(file, origin.directory, cancel)?;
    stamp.recheck(file).map_err(admission)?;
    Ok(Some(Facts {
        stamp: Some(stamp),
        length,
        digest,
    }))
}

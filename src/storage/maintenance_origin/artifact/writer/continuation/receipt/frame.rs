use super::super::super::super::super::super::locks::FixedFileStamp;
use super::super::super::super::{codec::encode, files::recheck::recheck, OriginFacts, FRAME};
use crate::error::NativeError;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

pub(super) fn verify(
    file: &mut File,
    before: FixedFileStamp,
    facts: OriginFacts,
    index: u64,
) -> Result<(), NativeError> {
    file.seek(SeekFrom::Start(index * FRAME as u64))?;
    let mut last = [0; FRAME];
    file.read_exact(&mut last)?;
    recheck(before, file)?;
    if last != encode(facts) {
        return Err(NativeError::InvalidInput(
            "artifact_origin_receipt_changed".into(),
        ));
    }
    Ok(())
}

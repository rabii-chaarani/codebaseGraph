use std::io::Read;

use crate::error::NativeError;
use crate::storage::locks::{FixedFileStamp, RootedDirectory};

use crate::storage::layout::generation::file_evidence::{recheck::recheck, stamp::stamp};
use crate::storage::layout::generation::identifier::valid as valid_generation_id;

mod schema;
mod text;
use schema::Current;

pub(crate) fn read_current(
    root: &RootedDirectory,
) -> Result<([u8; 128], u8, FixedFileStamp), NativeError> {
    read_named(root, b"active.json")
}

pub(in crate::storage) fn read_named(
    root: &RootedDirectory,
    name: &[u8],
) -> Result<([u8; 128], u8, FixedFileStamp), NativeError> {
    let file = root.open_readonly_file(name)?;
    let before = stamp(&file)?;
    if before.len() > 1024 {
        return Err(NativeError::InvalidInput("generation_current_size".into()));
    }
    let mut bytes = [0; 1024];
    let mut cursor = &file;
    cursor.read_exact(&mut bytes[..before.len() as usize])?;
    let current: Current = serde_json::from_slice(&bytes[..before.len() as usize])?;
    let _ = (current.published_at, current.activated_at_ms);
    if current.schema_version != 2
        || !valid_generation_id(
            &current.generation_id.bytes[..usize::from(current.generation_id.len)],
        )
    {
        return Err(NativeError::InvalidInput(
            "generation_current_invalid".into(),
        ));
    }
    recheck(before, &file)?;
    Ok((
        current.generation_id.bytes,
        current.generation_id.len,
        before,
    ))
}

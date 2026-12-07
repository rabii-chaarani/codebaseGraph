use crate::{error::NativeError, storage::locks::encode_coordination_incarnation};
use std::{
    fs::File,
    io::{Seek, SeekFrom, Write},
};

pub(super) fn write_creation_header(
    mut file: &File,
    incarnation: [u8; 32],
) -> Result<(), NativeError> {
    if file.metadata()?.len() != 0 {
        return Err(NativeError::InvalidInput(
            "coordination_creation_not_empty".into(),
        ));
    }
    let bytes = encode_coordination_incarnation(incarnation);
    file.seek(SeekFrom::Start(0))?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    Ok(())
}

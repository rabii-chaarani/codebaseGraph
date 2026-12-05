use super::{read_coordination_header, File, COORDINATION_HEADER_BYTES};
#[cfg(windows)]
use crate::storage::locks::created_file_nonce;
use crate::storage::locks::lease::coordination::header::decode_coordination_incarnation;
use crate::{error::NativeError, storage::locks::file_link_count};

pub(crate) fn read_coordination_incarnation(file: &File) -> Result<Option<[u8; 32]>, NativeError> {
    if file_link_count(file)? != 1 {
        return Ok(None);
    }
    let mut bytes = [0; COORDINATION_HEADER_BYTES];
    match read_coordination_header(file, &mut bytes) {
        Ok(true) => {}
        Ok(false) => return Ok(None),
        #[cfg(windows)]
        Err(error) if error.raw_os_error() == Some(33) => {
            // A live owner excludes data reads on another handle. Its durable
            // birth nonce is also available as metadata without weakening locks.
            return Ok(created_file_nonce(file)?);
        }
        Err(error) => return Err(error.into()),
    }
    Ok(decode_coordination_incarnation(&bytes))
}

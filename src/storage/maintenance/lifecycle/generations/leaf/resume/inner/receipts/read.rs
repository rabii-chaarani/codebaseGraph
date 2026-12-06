use std::io::ErrorKind;

use crate::storage::locks::{FileIdentity, FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::files::record::read_handle;
use crate::storage::maintenance::lifecycle::generations::inventory::evidence_error::EvidenceError;

pub(super) fn read<const N: usize>(
    directory: &RootedDirectory,
    name: &[u8],
    id: FileIdentity,
    expected: &[u8; N],
    optional: bool,
) -> Result<Option<FixedFileStamp>, EvidenceError> {
    let file = match directory.open_readonly_file(name) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound && optional => return Ok(None),
        Err(error) => return Err(EvidenceError::Io(error.kind())),
    };
    let (bytes, actual) = read_handle(&file)?;
    if &bytes != expected || actual.identity() != id {
        return Err(EvidenceError::Changed);
    }
    Ok(Some(actual))
}

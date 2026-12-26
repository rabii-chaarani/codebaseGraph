use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::{file_identity, FileIdentity};

use super::super::super::super::reject_file_alias;
use super::Cohort;

pub(in crate::storage::maintenance::lifecycle::ownership::reference_epoch::root) fn open(
    root: &Path,
    identity: FileIdentity,
) -> Result<Option<Cohort>, NativeError> {
    let path = root.join(".use-cohort.json");
    // Recheck immediately before open, even after checking the root controls.
    reject_file_alias(&path)?;
    let mut file = File::open(&path)?;
    let length = file.metadata()?.len();
    if length > 1024 || file_identity(&file)? != identity {
        return Ok(None);
    }
    let mut bytes = [0; 1024];
    file.read_exact(&mut bytes[..length as usize])?;
    let record = serde_json::from_slice(&bytes[..length as usize])?;
    Ok(Some(Cohort {
        path,
        record,
        _file: file,
    }))
}

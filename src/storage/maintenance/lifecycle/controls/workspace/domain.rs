use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use std::fs::File;

#[cfg(windows)]
const DOMAIN_BOUND: u64 = 8 * 1024 * 1024;
#[cfg(not(windows))]
const DOMAIN_BOUND: u64 = 256 * 1024;

pub(in super::super) fn read(file: File) -> Result<Option<ReferenceDomain>, NativeError> {
    if file.metadata()?.len() > DOMAIN_BOUND {
        return Ok(None);
    }
    Ok(Some(serde_json::from_reader(file)?))
}

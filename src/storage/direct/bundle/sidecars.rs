#[cfg(test)]
use super::checksum::sha256_path;
use super::{checksum::validate_checksum, sidecar_path};
use crate::error::NativeError;
#[cfg(test)]
use crate::storage::layout::sidecars::DIRECT_DB_SIDECAR_SUFFIXES;
use std::{collections::BTreeMap, path::Path};

#[cfg(test)]
pub(in crate::storage::direct) fn sidecar_checksums(
    db_candidate_path: &Path,
) -> Result<BTreeMap<String, String>, NativeError> {
    let mut checksums = BTreeMap::new();
    for suffix in DIRECT_DB_SIDECAR_SUFFIXES {
        let path = sidecar_path(db_candidate_path, suffix);
        if path.exists() {
            checksums.insert((*suffix).to_string(), sha256_path(&path)?);
        }
    }
    Ok(checksums)
}

pub(in crate::storage::direct) fn validate_sidecar_checksums(
    db_path: &Path,
    checksums: &BTreeMap<String, String>,
) -> Result<(), NativeError> {
    for (suffix, expected) in checksums {
        let promoted_path = sidecar_path(db_path, suffix);
        validate_checksum(
            &promoted_path,
            expected,
            &format!("database sidecar .{suffix}"),
        )?;
    }
    Ok(())
}

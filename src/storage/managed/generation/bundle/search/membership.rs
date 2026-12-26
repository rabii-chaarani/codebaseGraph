use super::checksum::validate_search_checksum;
use crate::error::NativeError;
use crate::storage::layout::sidecars::DIRECT_DB_SIDECAR_SUFFIXES;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

pub(super) fn validate_search_files(
    db_path: &Path,
    expected: &BTreeMap<String, String>,
) -> Result<(), NativeError> {
    let search_suffixes = DIRECT_DB_SIDECAR_SUFFIXES
        .iter()
        .copied()
        .filter(|suffix| suffix.starts_with("search."))
        .collect::<Vec<_>>();
    if expected.len() != search_suffixes.len()
        || search_suffixes
            .iter()
            .any(|suffix| !expected.contains_key(*suffix))
    {
        return Err(NativeError::InvalidInput(
            "managed search sidecar metadata has an incomplete file set".to_string(),
        ));
    }
    for suffix in search_suffixes {
        let path = PathBuf::from(format!("{}.{suffix}", db_path.display()));
        validate_search_checksum(&path, &expected[suffix])?;
    }
    Ok(())
}

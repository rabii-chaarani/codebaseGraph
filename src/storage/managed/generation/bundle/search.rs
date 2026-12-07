mod checksum;
mod membership;

use crate::error::NativeError;
use crate::storage::layout::generation::GenerationPaths;
use serde::Deserialize;
use std::{collections::BTreeMap, fs};

#[derive(Debug, Deserialize)]
struct SearchManifestEnvelope {
    #[serde(default)]
    search_backend: Option<SearchBackendEnvelope>,
}

#[derive(Debug, Deserialize)]
struct SearchBackendEnvelope {
    #[serde(default)]
    files: BTreeMap<String, String>,
}

pub(super) fn validate_manifest(paths: &GenerationPaths) -> Result<(), NativeError> {
    let manifest: SearchManifestEnvelope =
        serde_json::from_str(&fs::read_to_string(paths.manifest_path())?)?;
    if let Some(search_backend) = manifest.search_backend.as_ref() {
        return membership::validate_search_files(&paths.db_path(), &search_backend.files);
    }
    Ok(())
}

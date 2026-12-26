mod binding;
mod io;

use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum DirectPublishPhase {
    Prepared,
    DatabasePromoted,
    ManifestPromoted,
    Committed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct DirectPublishJournal {
    pub phase: DirectPublishPhase,
    pub db_path: PathBuf,
    pub db_candidate_path: PathBuf,
    pub manifest_path: PathBuf,
    pub manifest_candidate_path: PathBuf,
    pub db_sha256: String,
    pub manifest_sha256: String,
    #[serde(default)]
    pub sidecar_sha256: BTreeMap<String, String>,
}

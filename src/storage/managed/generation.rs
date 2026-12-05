pub(super) mod bundle;
pub(super) mod errors;
pub(super) mod metadata;

use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) const MANAGED_SCHEMA_VERSION: u64 = 2;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ActiveGeneration {
    #[serde(default = "managed_schema_version")]
    pub schema_version: u64,
    pub generation_id: String,
    #[serde(default)]
    pub published_at: String,
    #[serde(default)]
    pub activated_at_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct GenerationMetadata {
    #[serde(default = "managed_schema_version")]
    pub schema_version: u64,
    pub generation_id: String,
    #[serde(default)]
    pub created_at_ms: u64,
    #[serde(default)]
    pub published_at_ms: u64,
    #[serde(default)]
    pub base_generation_id: Option<String>,
    #[serde(default)]
    pub logical_size_bytes: u64,
    #[serde(default)]
    pub physical_size_bytes: u64,
    #[serde(default)]
    pub node_count: usize,
    #[serde(default)]
    pub edge_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct GenerationRetirement {
    #[serde(default = "managed_schema_version")]
    pub schema_version: u64,
    pub retired_at_ms: u64,
}

fn managed_schema_version() -> u64 {
    MANAGED_SCHEMA_VERSION
}

pub(super) fn unix_time_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

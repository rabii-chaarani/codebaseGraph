#[cfg(test)]
mod options;

use serde::{Deserialize, Serialize};

const fn default_spill_chunk_mib() -> u64 {
    crate::api::context::DEFAULT_SPILL_CHUNK_MIB
}

const fn default_max_parallelism() -> usize {
    crate::api::context::DEFAULT_MAX_PARALLELISM
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[cfg_attr(test, derive(Default))]
pub struct NativeSyntaxMaterializationRequest {
    pub source_root: String,
    pub repository_label: String,
    pub mode: String,
    pub excluded_parts: Vec<String>,
    #[serde(default)]
    pub include_patterns: Vec<String>,
    #[serde(default)]
    pub exclude_patterns: Vec<String>,
    #[serde(default)]
    pub ignore_patterns: Vec<String>,
    #[serde(default)]
    pub candidate_paths: Vec<String>,
    #[serde(default = "default_parallel")]
    pub parallel: bool,
    #[serde(default = "default_spill_chunk_mib")]
    pub spill_chunk_mib: u64,
    #[serde(default = "default_max_parallelism")]
    pub max_parallelism: usize,
    #[serde(default)]
    pub progress: bool,
}

pub type MaterializationInput = NativeSyntaxMaterializationRequest;

fn default_parallel() -> bool {
    true
}

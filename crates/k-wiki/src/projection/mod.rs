//! Versioned projection storage.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt, fs, io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    diagnostic::Diagnostic,
    model::{Bundle, WikiProjection},
    WIKI_SCHEMA_VERSION,
};

pub const STATE_ROOT_DIR: &str = ".kwiki";
pub const STAGING_DIR: &str = "staging";
pub const GENERATIONS_DIR: &str = "generations";
pub const PROJECTIONS_DIR: &str = "projections";
pub const SEARCH_DIR: &str = "search";
pub const CACHE_DIR: &str = "cache";
pub const SITE_DIR: &str = "site";
pub const MANIFEST_FILE: &str = "manifest.json";
pub const CURRENT_FILE: &str = "current.json";
pub const DIAGNOSTICS_FILE: &str = "diagnostics.json";

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GenerationToken {
    pub generation_id: String,
    pub sequence: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GenerationPointer {
    pub generation_id: String,
    pub sequence: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct PublishedBundleArtifact {
    pub bundle_id: String,
    pub root_path: String,
    pub source_revision: Option<String>,
    pub projection_path: String,
    pub search_path: Option<String>,
    pub content_hash: String,
    pub output_hash: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectionManifest {
    pub schema_version: u32,
    pub generation: GenerationPointer,
    pub last_successful_generation: GenerationPointer,
    pub generated_at: String,
    pub okf_version: String,
    pub source_revision: Option<String>,
    pub build_duration_ms: u64,
    pub bundle_roots: BTreeMap<String, String>,
    pub bundles: BTreeMap<String, PublishedBundleArtifact>,
    pub dependency_edges: BTreeMap<String, BundleDependencyIndex>,
    pub content_hashes: BTreeMap<String, String>,
    pub output_hashes: BTreeMap<String, String>,
    pub diagnostics_path: String,
    pub diagnostics_hash: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct BundleCacheEntry {
    pub schema_version: u32,
    pub bundle_id: String,
    pub generation_id: String,
    pub content_hash: String,
    pub output_hash: String,
    pub projection_path: String,
    pub search_path: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct BundleDependencyIndex {
    pub concept_sources: BTreeMap<String, ConceptDependency>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ConceptDependency {
    pub concept_id: String,
    pub source_path: String,
    pub search_document: String,
    pub outgoing_targets: BTreeSet<String>,
    pub ancestor_directories: BTreeSet<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct BundleInvalidation {
    pub concept_pages: BTreeSet<String>,
    pub search_documents: BTreeSet<String>,
    pub backlink_pages: BTreeSet<String>,
    pub directory_pages: BTreeSet<String>,
    pub history_pages: BTreeSet<String>,
    pub outbound_edges: BTreeSet<OutboundEdgeInvalidation>,
    pub aggregate_history: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct OutboundEdgeInvalidation {
    pub source_id: String,
    pub target_id: String,
}

#[derive(Clone, Debug)]
pub struct BundlePublication {
    pub bundle: Bundle,
    pub dependency_index: BundleDependencyIndex,
    pub search_artifact: Option<Vec<u8>>,
}

#[derive(Clone, Debug)]
pub struct PublishRequest {
    pub token: GenerationToken,
    pub generated_at: String,
    pub okf_version: String,
    pub source_revision: Option<String>,
    pub build_duration_ms: u64,
    pub bundles: Vec<BundlePublication>,
    pub diagnostics: Vec<Diagnostic>,
    pub inject_failure: Option<FailurePoint>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FailurePoint {
    AfterStageWrite,
    BeforePointerSwap,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CacheStatus {
    Hit,
    Mixed,
    Miss,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PublishOutcome {
    pub cache_status: CacheStatus,
    pub manifest: ProjectionManifest,
    pub published: bool,
}

#[derive(Debug)]
pub enum ProjectionStoreError {
    Io(io::Error),
    Serde(serde_json::Error),
    StaleGeneration { attempted: u64, latest: u64 },
    Validation(String),
    FailureInjected(FailurePoint),
}

#[derive(Default)]
struct StoreRuntime {
    latest_issued_sequence: u64,
    latest_published_sequence: u64,
}

#[derive(Clone, Default)]
pub struct ProjectionStore {
    repository_root: PathBuf,
    runtime: Arc<Mutex<StoreRuntime>>,
}

#[derive(Clone)]
struct PreparedBundle {
    bundle_id: String,
    root_path: String,
    source_revision: Option<String>,
    dependency_index: BundleDependencyIndex,
    projection_bytes: Vec<u8>,
    search_bytes: Option<Vec<u8>>,
    content_hash: String,
    output_hash: String,
}

struct StageWriteContext<'a> {
    request: &'a PublishRequest,
    current_manifest: Option<&'a ProjectionManifest>,
    prepared_bundles: &'a [PreparedBundle],
    generation_pointer: GenerationPointer,
    diagnostics_bytes: Vec<u8>,
    diagnostics_hash: String,
}

pub fn content_hash_for_projection(
    projection: &WikiProjection,
) -> Result<String, ProjectionStoreError> {
    let mut normalized = projection.clone();
    normalized.normalize();
    Ok(hex_digest(&stable_json_bytes(&normalized)?))
}
mod ancestors;
mod dependencies;
mod invalidation;
use ancestors::*;
mod scope;
use scope::*;
mod hash;
use hash::*;
mod cache;
mod preparation;
use cache::*;
mod reuse;
use reuse::*;
mod file;
use file::*;
mod atomic;
use atomic::*;
mod manifest;
mod stage;
use manifest::*;
mod artifact;
mod copy;
mod integrity;
mod validate;
use integrity::*;
mod cache_entries;
mod error;
mod generation;
mod layout;
use generation::*;
mod activation;
mod cache_lookup;
mod publication;
mod staging;
#[cfg(test)]
mod tests;

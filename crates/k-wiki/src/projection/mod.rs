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

impl fmt::Display for ProjectionStoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "projection store I/O failed: {error}"),
            Self::Serde(error) => write!(f, "projection store serialization failed: {error}"),
            Self::StaleGeneration { attempted, latest } => write!(
                f,
                "stale generation token {attempted} cannot publish after {latest}"
            ),
            Self::Validation(message) => write!(f, "projection validation failed: {message}"),
            Self::FailureInjected(point) => write!(f, "failure injected at {point:?}"),
        }
    }
}

impl std::error::Error for ProjectionStoreError {}

impl From<io::Error> for ProjectionStoreError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<serde_json::Error> for ProjectionStoreError {
    fn from(value: serde_json::Error) -> Self {
        Self::Serde(value)
    }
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

impl ProjectionStore {
    pub fn new(repository_root: impl Into<PathBuf>) -> Self {
        Self {
            repository_root: repository_root.into(),
            runtime: Arc::new(Mutex::new(StoreRuntime::default())),
        }
    }

    pub fn state_root(&self) -> PathBuf {
        self.repository_root.join(STATE_ROOT_DIR)
    }

    pub fn initialize(&self) -> Result<(), ProjectionStoreError> {
        self.ensure_layout()
    }

    pub fn begin_generation(&self) -> GenerationToken {
        let mut runtime = self
            .runtime
            .lock()
            .expect("projection runtime mutex poisoned");
        runtime.latest_issued_sequence += 1;
        let sequence = runtime.latest_issued_sequence;
        drop(runtime);

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();

        GenerationToken {
            generation_id: format!("gen-{sequence:020}-{unique:x}"),
            sequence,
        }
    }

    pub fn load_manifest(&self) -> Result<Option<ProjectionManifest>, ProjectionStoreError> {
        read_json_if_exists(self.state_root().join(MANIFEST_FILE))
    }

    pub fn load_current_generation(
        &self,
    ) -> Result<Option<GenerationPointer>, ProjectionStoreError> {
        read_json_if_exists(self.state_root().join(CURRENT_FILE))
    }

    pub fn is_cache_hit(
        &self,
        bundle_id: &str,
        content_hash: &str,
    ) -> Result<bool, ProjectionStoreError> {
        let cache_path = self
            .state_root()
            .join(CACHE_DIR)
            .join(format!("{content_hash}.json"));
        let Some(entry): Option<BundleCacheEntry> = read_json_if_exists(cache_path)? else {
            return Ok(false);
        };

        if entry.bundle_id != bundle_id {
            return Ok(false);
        }

        let generation_root = self
            .state_root()
            .join(GENERATIONS_DIR)
            .join(&entry.generation_id);

        let projection_exists = generation_root.join(&entry.projection_path).exists();
        let search_exists = entry
            .search_path
            .as_deref()
            .map(|path| generation_root.join(path).exists())
            .unwrap_or(true);

        Ok(projection_exists && search_exists)
    }

    pub fn publish(&self, request: PublishRequest) -> Result<PublishOutcome, ProjectionStoreError> {
        self.ensure_layout()?;

        let current_manifest = self.load_manifest()?;
        let diagnostics_bytes = stable_json_bytes(&request.diagnostics)?;
        let diagnostics_hash = hex_digest(&diagnostics_bytes);
        let prepared = request
            .bundles
            .iter()
            .map(PreparedBundle::from_publication)
            .collect::<Result<Vec<_>, _>>()?;

        let cache_status = cache_status(&prepared, current_manifest.as_ref());
        if is_full_cache_hit(
            &request,
            current_manifest.as_ref(),
            &prepared,
            &diagnostics_hash,
        ) {
            return Ok(PublishOutcome {
                cache_status: CacheStatus::Hit,
                manifest: current_manifest.expect("cache hit requires an existing manifest"),
                published: false,
            });
        }

        let stage_root = self
            .state_root()
            .join(STAGING_DIR)
            .join(&request.token.generation_id);
        fs::create_dir_all(stage_root.join(PROJECTIONS_DIR))?;
        fs::create_dir_all(stage_root.join(SEARCH_DIR))?;
        fs::create_dir_all(stage_root.join(SITE_DIR))?;

        let generation_pointer = GenerationPointer {
            generation_id: request.token.generation_id.clone(),
            sequence: request.token.sequence,
        };

        let stage_context = StageWriteContext {
            request: &request,
            current_manifest: current_manifest.as_ref(),
            prepared_bundles: &prepared,
            generation_pointer,
            diagnostics_bytes,
            diagnostics_hash,
        };
        let manifest = self.write_stage(&stage_root, stage_context)?;

        if let Some(FailurePoint::AfterStageWrite) = request.inject_failure {
            let _ = fs::remove_dir_all(&stage_root);
            return Err(ProjectionStoreError::FailureInjected(
                FailurePoint::AfterStageWrite,
            ));
        }

        self.validate_generation(&stage_root, &manifest)?;

        let generation_root = self
            .state_root()
            .join(GENERATIONS_DIR)
            .join(&request.token.generation_id);
        fs::rename(&stage_root, &generation_root)?;

        if let Some(FailurePoint::BeforePointerSwap) = request.inject_failure {
            return Err(ProjectionStoreError::FailureInjected(
                FailurePoint::BeforePointerSwap,
            ));
        }

        let latest = {
            let runtime = self
                .runtime
                .lock()
                .expect("projection runtime mutex poisoned");
            runtime.latest_issued_sequence
        };
        if request.token.sequence < latest {
            let _ = fs::remove_dir_all(&generation_root);
            return Err(ProjectionStoreError::StaleGeneration {
                attempted: request.token.sequence,
                latest,
            });
        }

        write_json_atomically(self.state_root().join(MANIFEST_FILE), &manifest)?;
        write_json_atomically(self.state_root().join(CURRENT_FILE), &manifest.generation)?;
        self.write_cache_entries(&manifest)?;

        let mut runtime = self
            .runtime
            .lock()
            .expect("projection runtime mutex poisoned");
        runtime.latest_published_sequence = request.token.sequence;
        drop(runtime);

        Ok(PublishOutcome {
            cache_status,
            manifest,
            published: true,
        })
    }

    fn ensure_layout(&self) -> Result<(), ProjectionStoreError> {
        fs::create_dir_all(self.state_root().join(STAGING_DIR))?;
        fs::create_dir_all(self.state_root().join(GENERATIONS_DIR))?;
        fs::create_dir_all(self.state_root().join(CACHE_DIR))?;
        fs::create_dir_all(self.state_root().join(SITE_DIR))?;
        Ok(())
    }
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
#[cfg(test)]
mod tests;

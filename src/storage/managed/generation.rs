use crate::error::NativeError;
use crate::storage::atomic::{sync_dir, write_json_atomically};
use crate::storage::layout::{generation::GenerationPaths, sidecars::direct_bundle_paths};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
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

#[derive(Debug)]
pub(super) enum ManagedValidationError {
    MissingReady(PathBuf),
    StaleBaseGeneration {
        expected: Option<String>,
        found: Option<String>,
    },
}

impl std::fmt::Display for ManagedValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingReady(path) => {
                write!(
                    formatter,
                    "candidate generation is not ready: {}",
                    path.display()
                )
            }
            Self::StaleBaseGeneration { expected, found } => write!(
                formatter,
                "stale generation base; expected active {:?}, found {:?}",
                expected, found
            ),
        }
    }
}

pub(super) fn write_generation_metadata_with_stats(
    paths: &GenerationPaths,
    base_generation_id: Option<String>,
    node_count: usize,
    edge_count: usize,
) -> Result<GenerationMetadata, NativeError> {
    validate_candidate_generation(paths)?;
    let sizes = generation_sizes(paths)?;
    let metadata = GenerationMetadata {
        schema_version: MANAGED_SCHEMA_VERSION,
        generation_id: paths.generation_id().to_string(),
        created_at_ms: unix_time_ms(),
        published_at_ms: 0,
        base_generation_id,
        logical_size_bytes: sizes.logical_size_bytes,
        physical_size_bytes: sizes.physical_size_bytes,
        node_count,
        edge_count,
    };
    write_json_atomically(&paths.metadata_path(), &metadata)?;
    sync_dir(paths.root())?;
    Ok(metadata)
}

pub(super) fn read_generation_metadata(
    paths: &GenerationPaths,
) -> Result<GenerationMetadata, NativeError> {
    let text = fs::read_to_string(paths.metadata_path())?;
    let metadata: GenerationMetadata = serde_json::from_str(&text)?;
    if metadata.schema_version != MANAGED_SCHEMA_VERSION
        || metadata.generation_id != paths.generation_id()
    {
        return Err(NativeError::InvalidInput(format!(
            "generation metadata does not match {}",
            paths.root().display()
        )));
    }
    Ok(metadata)
}

pub(super) fn validate_candidate_generation(paths: &GenerationPaths) -> Result<(), NativeError> {
    ensure_regular_file(&paths.db_path())?;
    ensure_regular_file(&paths.manifest_path())?;
    ensure_directory_without_symlinks(paths.root())?;
    let manifest: SearchManifestEnvelope =
        serde_json::from_str(&fs::read_to_string(paths.manifest_path())?)?;
    if let Some(search_backend) = manifest.search_backend.as_ref() {
        validate_search_sidecar_checksums(&paths.db_path(), &search_backend.files)?;
    }
    Ok(())
}

fn validate_search_sidecar_checksums(
    db_path: &Path,
    expected: &BTreeMap<String, String>,
) -> Result<(), NativeError> {
    let search_suffixes = crate::storage::layout::sidecars::DIRECT_DB_SIDECAR_SUFFIXES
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
        let path = PathBuf::from(format!("{}.{}", db_path.display(), suffix));
        ensure_regular_file(&path)?;
        if sha256_path(&path)? != expected[suffix] {
            return Err(NativeError::InvalidInput(format!(
                "managed search sidecar checksum mismatch: {}",
                path.display()
            )));
        }
    }
    Ok(())
}

fn sha256_path(path: &Path) -> Result<String, NativeError> {
    let mut file = fs::File::open(path)?;
    let mut digest = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        digest.update(&buffer[..read]);
    }
    Ok(format!("{:x}", digest.finalize()))
}

pub(super) fn validate_ready_generation(paths: &GenerationPaths) -> Result<(), NativeError> {
    validate_candidate_generation(paths)?;
    if !paths.ready_path().exists() {
        return Err(NativeError::InvalidInput(
            ManagedValidationError::MissingReady(paths.ready_path()).to_string(),
        ));
    }
    ensure_regular_file(&paths.ready_path())?;
    read_generation_metadata(paths)?;
    Ok(())
}

fn generation_sizes(paths: &GenerationPaths) -> Result<FileSizeSummary, NativeError> {
    let mut logical = 0_u64;
    let mut physical = 0_u64;
    for path in direct_bundle_paths(&paths.db_path()) {
        if path.exists() {
            let metadata = fs::metadata(&path)?;
            logical += metadata.len();
            physical += allocated_size(&metadata);
        }
    }
    let manifest = paths.manifest_path();
    if manifest.exists() {
        let metadata = fs::metadata(&manifest)?;
        logical += metadata.len();
        physical += allocated_size(&metadata);
    }
    Ok(FileSizeSummary {
        logical_size_bytes: logical,
        physical_size_bytes: physical,
    })
}

fn ensure_regular_file(path: &Path) -> Result<(), NativeError> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() {
        return Err(NativeError::InvalidInput(format!(
            "refusing to use symlinked file {}",
            path.display()
        )));
    }
    if metadata.is_file() {
        Ok(())
    } else {
        Err(NativeError::InvalidInput(format!(
            "expected regular file {}",
            path.display()
        )))
    }
}

pub(super) fn ensure_directory_without_symlinks(path: &Path) -> Result<(), NativeError> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() {
        return Err(NativeError::InvalidInput(format!(
            "refusing to use symlinked path {}",
            path.display()
        )));
    }
    if metadata.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let child = entry.path();
            let child_metadata = fs::symlink_metadata(&child)?;
            if child_metadata.file_type().is_symlink() {
                return Err(NativeError::InvalidInput(format!(
                    "refusing to use symlinked path {}",
                    child.display()
                )));
            }
            if child_metadata.is_dir() {
                ensure_directory_without_symlinks(&child)?;
            }
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy)]
struct FileSizeSummary {
    logical_size_bytes: u64,
    physical_size_bytes: u64,
}

#[cfg(unix)]
fn allocated_size(metadata: &fs::Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    metadata.blocks().saturating_mul(512)
}

#[cfg(not(unix))]
fn allocated_size(metadata: &fs::Metadata) -> u64 {
    metadata.len()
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

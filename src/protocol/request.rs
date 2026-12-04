use super::manifest::{LanguageProfile, NativeManifest};
use super::{
    GRAPH_BUILD_DIGEST_FORMAT_VERSION, PROFILE_COMPATIBILITY_VERSION, SEARCH_BACKEND_FORMAT_VERSION,
};
use crate::error::NativeError;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const fn default_spill_chunk_mib() -> u64 {
    crate::api::context::DEFAULT_SPILL_CHUNK_MIB
}

const fn default_max_parallelism() -> usize {
    crate::api::context::DEFAULT_MAX_PARALLELISM
}

#[derive(Debug, Clone, Deserialize)]
pub struct NativeSyntaxMaterializationRequest {
    pub source_root: String,
    pub repository_label: String,
    pub mode: String,
    pub parser_version: String,
    pub manifest_schema_version: u64,
    pub ontology: String,
    #[serde(default)]
    pub ontology_schema: OntologySchema,
    pub previous_manifest: Option<NativeManifest>,
    pub profiles: Vec<LanguageProfile>,
    pub excluded_parts: Vec<String>,
    #[serde(default)]
    pub include_patterns: Vec<String>,
    #[serde(default)]
    pub exclude_patterns: Vec<String>,
    #[serde(default)]
    pub ignore_patterns: Vec<String>,
    #[serde(default)]
    pub candidate_paths: Vec<String>,
    #[serde(default)]
    pub artifact_root: String,
    pub db_path: String,
    pub include_fts: bool,
    #[serde(default)]
    pub schema_statements: Vec<String>,
    pub staging_dir: String,
    #[serde(default)]
    pub atomic_rebuild: bool,
    #[serde(default)]
    pub strict: bool,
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

impl NativeSyntaxMaterializationRequest {
    pub(crate) fn resolved_artifact_root(&self) -> PathBuf {
        if !self.artifact_root.trim().is_empty() {
            return PathBuf::from(&self.artifact_root);
        }

        let staging_dir = Path::new(&self.staging_dir);
        if let Some(parent) = staging_dir.parent() {
            return parent.join("artifacts");
        }

        let db_path = Path::new(&self.db_path);
        if let Some(parent) = db_path.parent() {
            return parent.join("artifacts");
        }

        staging_dir.join("artifacts")
    }

    pub(crate) fn graph_build_compatibility_digest(&self) -> Result<String, NativeError> {
        let mut ontology_relation_types = self.ontology_schema.relation_types.clone();
        ontology_relation_types.sort_by(|left, right| left.name.cmp(&right.name));
        for relation in &mut ontology_relation_types {
            relation.source_types.sort();
            relation.target_types.sort();
        }

        let mut profiles = self.profiles.clone();
        profiles.sort_by(|left, right| left.language.cmp(&right.language));
        for profile in &mut profiles {
            profile.suffixes.sort();
            profile.root_node_types.sort();
            profile
                .capture_mappings
                .sort_by(|left, right| left.capture_name.cmp(&right.capture_name));
            for mapping in &mut profile.capture_mappings {
                mapping.parser_node_types.sort();
                mapping.relation_types.sort();
            }
        }

        let mut excluded_parts = self.excluded_parts.clone();
        excluded_parts.sort();
        let mut include_patterns = self.include_patterns.clone();
        include_patterns.sort();
        let mut exclude_patterns = self.exclude_patterns.clone();
        exclude_patterns.sort();
        let mut ignore_patterns = self.ignore_patterns.clone();
        ignore_patterns.sort();
        let mut schema_statements = self.schema_statements.clone();
        schema_statements.sort();

        let payload = serde_json::to_vec(&GraphBuildDigestInput {
            format_version: GRAPH_BUILD_DIGEST_FORMAT_VERSION,
            profile_compatibility_version: PROFILE_COMPATIBILITY_VERSION,
            source_root: &self.source_root,
            repository_label: &self.repository_label,
            manifest_schema_version: self.manifest_schema_version,
            ontology: &self.ontology,
            ontology_relation_types: &ontology_relation_types,
            parser_version: &self.parser_version,
            profiles: &profiles,
            excluded_parts: &excluded_parts,
            include_patterns: &include_patterns,
            exclude_patterns: &exclude_patterns,
            ignore_patterns: &ignore_patterns,
            include_fts: self.include_fts,
            search_backend_format_version: self
                .include_fts
                .then_some(SEARCH_BACKEND_FORMAT_VERSION),
            schema_statements: &schema_statements,
        })?;
        Ok(hex_lower(Sha256::digest(payload).as_ref()))
    }

    pub(crate) fn validate_execution_options(&self) -> Result<(), NativeError> {
        if self.spill_chunk_mib == 0 || self.max_parallelism == 0 {
            return Err(NativeError::InvalidInput(
                "spill_chunk_mib and max_parallelism must be positive".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Serialize)]
struct GraphBuildDigestInput<'a> {
    format_version: u64,
    profile_compatibility_version: u64,
    source_root: &'a str,
    repository_label: &'a str,
    manifest_schema_version: u64,
    ontology: &'a str,
    ontology_relation_types: &'a [OntologyRelationType],
    parser_version: &'a str,
    profiles: &'a [LanguageProfile],
    excluded_parts: &'a [String],
    include_patterns: &'a [String],
    exclude_patterns: &'a [String],
    ignore_patterns: &'a [String],
    include_fts: bool,
    search_backend_format_version: Option<u64>,
    schema_statements: &'a [String],
}

fn hex_lower(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct OntologySchema {
    #[serde(default)]
    pub relation_types: Vec<OntologyRelationType>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct OntologyRelationType {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub source_types: Vec<String>,
    #[serde(default)]
    pub target_types: Vec<String>,
}

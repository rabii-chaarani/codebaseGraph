use super::{LanguageProfile, NativeSyntaxMaterializationRequest, OntologyRelationType};
use crate::error::NativeError;
use crate::protocol::{
    GRAPH_BUILD_DIGEST_FORMAT_VERSION, PROFILE_COMPATIBILITY_VERSION, SEARCH_BACKEND_FORMAT_VERSION,
};
use serde::Serialize;
use sha2::{Digest, Sha256};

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

impl NativeSyntaxMaterializationRequest {
    pub(crate) fn graph_build_compatibility_digest(&self) -> Result<String, NativeError> {
        let payload = serde_json::to_vec(&GraphBuildDigestInput {
            format_version: GRAPH_BUILD_DIGEST_FORMAT_VERSION,
            profile_compatibility_version: PROFILE_COMPATIBILITY_VERSION,
            source_root: &self.source_root,
            repository_label: &self.repository_label,
            manifest_schema_version: self.manifest_schema_version,
            ontology: &self.ontology,
            ontology_relation_types: &self.sorted_relations(),
            parser_version: &self.parser_version,
            profiles: &self.sorted_profiles(),
            excluded_parts: &sorted(&self.excluded_parts),
            include_patterns: &sorted(&self.include_patterns),
            exclude_patterns: &sorted(&self.exclude_patterns),
            ignore_patterns: &sorted(&self.ignore_patterns),
            include_fts: self.include_fts,
            search_backend_format_version: self
                .include_fts
                .then_some(SEARCH_BACKEND_FORMAT_VERSION),
            schema_statements: &sorted(&self.schema_statements),
        })?;
        Ok(hex_lower(Sha256::digest(payload).as_ref()))
    }

    fn sorted_relations(&self) -> Vec<OntologyRelationType> {
        let mut ontology_relation_types = self.ontology_schema.relation_types.clone();
        ontology_relation_types.sort_by(|left, right| left.name.cmp(&right.name));
        for relation in &mut ontology_relation_types {
            relation.source_types.sort();
            relation.target_types.sort();
        }

        ontology_relation_types
    }

    fn sorted_profiles(&self) -> Vec<LanguageProfile> {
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

        profiles
    }
}

fn sorted(values: &[String]) -> Vec<String> {
    let mut values = values.to_vec();
    values.sort();
    values
}

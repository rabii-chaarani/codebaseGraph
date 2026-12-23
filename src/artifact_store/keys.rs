use super::envelope::ARTIFACT_FORMAT_VERSION;
use super::ArtifactStore;
use crate::error::NativeError;
use crate::protocol::{
    LanguageProfile, NativeSyntaxMaterializationRequest, OntologySchema, SourceSnapshot,
    PROFILE_COMPATIBILITY_VERSION,
};
use serde::Serialize;
use sha2::{Digest, Sha256};

mod encoding;
pub(super) use crate::hash::hex_lower;
pub(super) use encoding::decode_key;
mod validation;
pub(super) use validation::{is_valid_artifact_prefix, validate_artifact_key};
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ArtifactKeyInput<'a> {
    pub(crate) source_root: &'a str,
    pub(crate) repository_label: &'a str,
    pub(crate) relative_path: &'a str,
    pub(crate) content_hash: &'a str,
    pub(crate) language: &'a str,
    pub(crate) parser_version: &'a str,
    pub(crate) profile: Option<&'a LanguageProfile>,
    pub(crate) ontology: &'a str,
    pub(crate) ontology_schema: &'a OntologySchema,
}

#[derive(Debug, Clone, Serialize)]
struct ArtifactKeyMaterial<'a> {
    artifact_format_version: u64,
    profile_compatibility_version: u64,
    source_root: &'a str,
    repository_label: &'a str,
    relative_path: &'a str,
    content_hash: &'a str,
    language: &'a str,
    parser_version: &'a str,
    profile: Option<&'a LanguageProfile>,
    ontology: &'a str,
    ontology_schema: &'a OntologySchema,
}

impl ArtifactStore {
    pub(crate) fn key_for_request(
        request: &NativeSyntaxMaterializationRequest,
        snapshot: &SourceSnapshot,
        profile: Option<&LanguageProfile>,
    ) -> Result<String, NativeError> {
        Self::versioned_key(request, snapshot, profile, ARTIFACT_FORMAT_VERSION)
    }

    pub(crate) fn versioned_key(
        request: &NativeSyntaxMaterializationRequest,
        snapshot: &SourceSnapshot,
        profile: Option<&LanguageProfile>,
        version: u64,
    ) -> Result<String, NativeError> {
        let language = snapshot.language.as_deref().unwrap_or_default();
        versioned(
            &ArtifactKeyInput {
                source_root: &request.source_root,
                repository_label: &request.repository_label,
                relative_path: &snapshot.path,
                content_hash: &snapshot.content_hash,
                language,
                parser_version: &request.parser_version,
                profile,
                ontology: &request.ontology,
                ontology_schema: &request.ontology_schema,
            },
            version,
        )
    }
}

#[cfg(test)]
pub(crate) fn artifact_key(input: &ArtifactKeyInput<'_>) -> Result<String, NativeError> {
    versioned(input, ARTIFACT_FORMAT_VERSION)
}

fn versioned(input: &ArtifactKeyInput<'_>, version: u64) -> Result<String, NativeError> {
    let material = ArtifactKeyMaterial {
        artifact_format_version: version,
        profile_compatibility_version: PROFILE_COMPATIBILITY_VERSION,
        source_root: input.source_root,
        repository_label: input.repository_label,
        relative_path: input.relative_path,
        content_hash: input.content_hash,
        language: input.language,
        parser_version: input.parser_version,
        profile: input.profile,
        ontology: input.ontology,
        ontology_schema: input.ontology_schema,
    };
    let encoded = serde_json::to_vec(&material)?;
    let digest = Sha256::digest(encoded);
    Ok(hex_lower(digest.as_ref()))
}

#[cfg(test)]
#[test]
fn artifact_hex_rejects_uppercase_and_non_ascii() {
    assert!(validation::lower_hex("09af"));
    assert!(!validation::lower_hex("0A"));
    assert!(!validation::lower_hex("٠"));
}

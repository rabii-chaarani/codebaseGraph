use super::envelope::ARTIFACT_FORMAT_VERSION;
use super::ArtifactStore;
use crate::error::NativeError;
use crate::protocol::{
    LanguageProfile, NativeSyntaxMaterializationRequest, OntologySchema, SourceSnapshot,
    PROFILE_COMPATIBILITY_VERSION,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fmt::Write as _;

const ARTIFACT_KEY_BYTES: usize = 32;
const ARTIFACT_KEY_HEX_LEN: usize = ARTIFACT_KEY_BYTES * 2;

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
        let language = snapshot.language.as_deref().unwrap_or_default();
        artifact_key(&ArtifactKeyInput {
            source_root: &request.source_root,
            repository_label: &request.repository_label,
            relative_path: &snapshot.path,
            content_hash: &snapshot.content_hash,
            language,
            parser_version: &request.parser_version,
            profile,
            ontology: &request.ontology,
            ontology_schema: &request.ontology_schema,
        })
    }
}

pub(super) fn validate_artifact_key(artifact_key: &str) -> Result<(), NativeError> {
    if artifact_key.len() != ARTIFACT_KEY_HEX_LEN {
        return Err(NativeError::InvalidInput(format!(
            "artifact key must be {ARTIFACT_KEY_HEX_LEN} hex characters"
        )));
    }
    if !artifact_key
        .bytes()
        .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(NativeError::InvalidInput(
            "artifact key must be lowercase hexadecimal".to_string(),
        ));
    }
    Ok(())
}

pub(super) fn is_valid_artifact_prefix(prefix: &str) -> bool {
    prefix.len() == 2
        && prefix
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

pub(super) fn decode_key(text: &str) -> [u8; 32] {
    let mut key = [0; 32];
    for (i, pair) in text.as_bytes().chunks_exact(2).enumerate() {
        let digit = |b: u8| if b <= b'9' { b - b'0' } else { b - b'a' + 10 };
        key[i] = (digit(pair[0]) << 4) | digit(pair[1]);
    }
    key
}

pub(crate) fn artifact_key(input: &ArtifactKeyInput<'_>) -> Result<String, NativeError> {
    let material = ArtifactKeyMaterial {
        artifact_format_version: ARTIFACT_FORMAT_VERSION,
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

pub(super) fn hex_lower(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(&mut output, "{byte:02x}").expect("writing to a String cannot fail");
    }
    output
}

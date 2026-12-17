use super::{NativeManifest, NativeSyntaxMaterializationRequest};

pub(super) fn can_reuse(
    previous: &NativeManifest,
    request: &NativeSyntaxMaterializationRequest,
) -> bool {
    request.mode != "full"
        && previous.schema_version == request.manifest_schema_version
        && previous.ontology == request.ontology
        && previous.parser_version == request.parser_version
}

pub(in crate::scan) fn requires_full_source_rebuild(
    request: &NativeSyntaxMaterializationRequest,
) -> bool {
    let Some(previous) = request.previous_manifest.as_ref() else {
        return true;
    };
    let current_digest = request.graph_build_compatibility_digest().ok();
    previous.graph_build_digest != current_digest
        || previous
            .files
            .values()
            .any(|entry| entry.artifact_key.as_deref().unwrap_or_default().is_empty())
}

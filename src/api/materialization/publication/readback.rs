use super::*;
pub(super) fn verify(
    db_path: &std::path::Path,
    manifest_path: &std::path::Path,
    artifact_root: &std::path::Path,
    response: &NativeSyntaxMaterializationResponse,
) -> Result<(), String> {
    let manifest = read_manifest(manifest_path)?;
    validate_candidate_bundle(db_path, manifest_path, artifact_root, &manifest, response)
}

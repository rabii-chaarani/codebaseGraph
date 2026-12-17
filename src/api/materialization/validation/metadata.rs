use super::*;
pub(super) fn validate(
    manifest_path: &Path,
    manifest: &NativeManifest,
    response: &NativeSyntaxMaterializationResponse,
) -> Result<(), String> {
    if manifest.schema_version != MATERIALIZATION_MANIFEST_SCHEMA_VERSION {
        return Err(format!(
            "published manifest {} has schema_version {}, expected {}",
            manifest_path.display(),
            manifest.schema_version,
            MATERIALIZATION_MANIFEST_SCHEMA_VERSION,
        ));
    }
    if manifest.graph_build_digest != response.graph_build_digest {
        return Err(format!(
            "published manifest {} has graph_build_digest {:?}, expected {:?}",
            manifest_path.display(),
            manifest.graph_build_digest,
            response.graph_build_digest
        ));
    }
    if manifest.search_backend != response.search_backend {
        return Err(format!(
            "published manifest {} does not match the materialized search backend",
            manifest_path.display()
        ));
    }
    entries(manifest_path, manifest, response)
}
fn entries(
    manifest_path: &Path,
    manifest: &NativeManifest,
    response: &NativeSyntaxMaterializationResponse,
) -> Result<(), String> {
    let expected_files = response
        .materialized_entries
        .iter()
        .map(|(path, entry)| (path.clone(), entry.clone().compact()))
        .collect::<BTreeMap<_, _>>();
    if manifest.files != expected_files {
        return Err(format!(
            "published manifest {} does not match materialized entries",
            manifest_path.display()
        ));
    }
    Ok(())
}

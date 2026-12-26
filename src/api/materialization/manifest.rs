use crate::protocol::{ManifestEntry, NativeManifest, NativeSyntaxMaterializationRequest};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub(crate) fn read_manifest(path: &Path) -> Result<NativeManifest, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("failed to read manifest {}: {error}", path.display()))?;
    serde_json::from_str(&text)
        .map_err(|error| format!("failed to parse manifest {}: {error}", path.display()))
}

pub(crate) fn write_manifest(
    path: &Path,
    request: &NativeSyntaxMaterializationRequest,
    materialized_entries: &BTreeMap<String, ManifestEntry>,
    graph_build_digest: Option<String>,
    search_backend: Option<crate::protocol::SearchBackendMetadata>,
) -> Result<NativeManifest, String> {
    let _reference_mutation =
        crate::storage::maintenance::lifecycle::ownership::ReferenceMutation::begin_producing(
            &request.resolved_artifact_root(),
        )
        .map_err(|error| error.to_string())?;
    let files = materialized_entries
        .iter()
        .map(|(path, entry)| (path.clone(), entry.clone().compact()))
        .collect();
    let manifest = NativeManifest {
        schema_version: request.manifest_schema_version,
        ontology: request.ontology.clone(),
        parser_version: request.parser_version.clone(),
        graph_build_digest,
        search_backend,
        files,
    };
    persist(path, &manifest)?;
    Ok(manifest)
}
fn persist(path: &Path, manifest: &NativeManifest) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create manifest directory {}: {error}",
                parent.display()
            )
        })?;
    }
    let text = serde_json::to_string_pretty(manifest).map_err(|error| error.to_string())?;
    fs::write(path, format!("{text}\n"))
        .map_err(|error| format!("failed to write manifest {}: {error}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests;

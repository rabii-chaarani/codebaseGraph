use crate::artifact_store::ArtifactStore;
use crate::protocol::{
    NativeManifest, NativeSyntaxMaterializationResponse, MATERIALIZATION_MANIFEST_SCHEMA_VERSION,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(super) fn validate_candidate_bundle(
    db_path: &Path,
    manifest_path: &Path,
    artifact_root: &Path,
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
    if let Some(search_backend) = manifest.search_backend.as_ref() {
        crate::search_index::validate(db_path, search_backend).map_err(|error| {
            format!(
                "published search sidecar for {} is invalid: {error}",
                db_path.display()
            )
        })?;
    }

    let node_count = crate::api::graph_read::count_graph_nodes(db_path)?;
    let edge_count = crate::api::graph_read::count_graph_edges(db_path)?;
    let expected_physical_nodes = (response.node_rows + response.edge_rows) as u64;
    let expected_physical_edges = response.connector_rows as u64;
    if node_count != expected_physical_nodes || edge_count != expected_physical_edges {
        return Err(format!(
            "published graph counts were nodes={node_count}, edges={edge_count}; expected physical nodes={expected_physical_nodes}, edges={expected_physical_edges}"
        ));
    }

    let artifact_store = ArtifactStore::new(artifact_root);
    let artifact_keys = artifact_store
        .list_keys()
        .map_err(|error| {
            format!(
                "failed to list artifacts in {}: {error}",
                artifact_root.display()
            )
        })?
        .into_iter()
        .collect::<BTreeSet<_>>();
    for (path, entry) in &manifest.files {
        let artifact_key = entry
            .artifact_key
            .as_deref()
            .ok_or_else(|| format!("manifest entry {path} is missing an artifact_key"))?;
        if artifact_key.is_empty() {
            return Err(format!("manifest entry {path} has an empty artifact_key"));
        }
        if !artifact_keys.contains(artifact_key) {
            return Err(format!(
                "manifest entry {path} references missing artifact {artifact_key}"
            ));
        }
    }
    Ok(())
}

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
    metadata::validate(manifest_path, manifest, response)?;
    graph::validate(db_path, manifest, response)?;
    artifacts::validate(artifact_root, manifest)
}
mod artifacts;
mod graph;
mod metadata;

#[cfg(test)]
mod tests;

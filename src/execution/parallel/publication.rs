use super::*;

pub(super) fn store(
    artifact_store: &ArtifactStore,
    request: &NativeSyntaxMaterializationRequest,
    artifact_key: &str,
    partition: &partition_builder::GraphPartition,
) -> Result<Option<crate::artifact_store::TransientPartition>, NativeError> {
    let transient = match artifact_store.store_partition(artifact_key, partition) {
        Ok(_) => None,
        Err(error) if crate::artifact_store::is_canonical_payload_conflict(&error) => {
            Some(crate::artifact_store::TransientPartition::create(
                Path::new(&request.staging_dir),
                artifact_key,
                partition,
            )?)
        }
        Err(error) => return Err(error),
    };
    Ok(transient)
}

pub(super) fn report(
    mut diagnostics: Vec<String>,
    fallback: bool,
    snapshot: &SourceSnapshot,
) -> Vec<String> {
    if fallback {
        diagnostics.push(format!("artifact cache publication conflict for {}; rebuilt from scanned source using a per-run copy; canonical cache preserved", snapshot.path));
    }
    diagnostics
}

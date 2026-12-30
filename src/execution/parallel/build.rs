use super::*;
pub(super) fn partition(
    request: &NativeSyntaxMaterializationRequest,
    snapshot: &SourceSnapshot,
    profile: &LanguageProfile,
    previous_entry: Option<&crate::protocol::ManifestEntry>,
    artifact_store: &ArtifactStore,
) -> Result<PartitionBuildResult, NativeError> {
    let artifact_key = ArtifactStore::key_for_request(request, snapshot, Some(profile))?;
    if let Some(result) = cached::previous(
        request,
        profile,
        previous_entry,
        snapshot,
        &artifact_key,
        artifact_store,
    )? {
        return Ok(result);
    }
    fresh(request, snapshot, profile, artifact_store, artifact_key)
}
fn fresh(
    request: &NativeSyntaxMaterializationRequest,
    snapshot: &SourceSnapshot,
    profile: &LanguageProfile,
    artifact_store: &ArtifactStore,
    artifact_key: String,
) -> Result<PartitionBuildResult, NativeError> {
    let snapshot = scan::spool_snapshot_for_build(request, snapshot)?;

    let (parse, parse_seconds) = source::parse(&snapshot, profile)?;
    let diagnostics = parse.diagnostics.clone();
    let graph_build_started = Instant::now();
    let mut partition = partition_builder::build_partition(request, &snapshot, parse)?;
    partition.set_artifact_key(artifact_key.clone());
    let accounted_bytes = partition_accounted_bytes(&partition, snapshot.byte_len);
    let graph_build_seconds = elapsed_seconds(graph_build_started);

    let transient = publication::store(artifact_store, request, &artifact_key, &partition)?;
    Ok(PartitionBuildResult {
        partition,
        diagnostics: publication::report(diagnostics, transient.is_some(), &snapshot),
        parse_seconds,
        graph_build_seconds,
        reused_artifact: false,
        transient,
        accounted_bytes,
    })
}

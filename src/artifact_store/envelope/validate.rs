use super::*;
pub(super) fn partition(
    envelope: ArtifactEnvelope,
    artifact_key: &str,
    expected: &ArtifactExpectations<'_>,
) -> Option<GraphPartition> {
    if !header(
        envelope.format_version,
        &envelope.artifact_key,
        artifact_key,
    ) {
        return None;
    }
    if envelope.partition.entry.path != expected.path
        || envelope.partition.entry.content_hash != expected.content_hash
        || envelope.partition.entry.language != expected.language
    {
        return None;
    }
    if envelope.partition.entry.artifact_key.as_deref() != Some(artifact_key) {
        return None;
    }

    let digest = partition_payload_sha256(&envelope.partition).ok()?;
    if envelope.partition_payload_sha256 != digest {
        return None;
    }
    envelope.partition.validate_raw_rows().ok()?;
    Some(envelope.partition)
}

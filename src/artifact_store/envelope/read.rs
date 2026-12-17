use super::*;
use std::io::{BufReader, Read};
pub(in crate::artifact_store) fn load_partition_file(
    file: File,
    artifact_key: &str,
    expected: &ArtifactExpectations<'_>,
) -> Result<Option<GraphPartition>, NativeError> {
    let file_bytes = file.metadata()?.len();
    let mut reader = BufReader::with_capacity(ARTIFACT_IO_BUFFER_BYTES, file);
    let envelope: ArtifactEnvelope =
        match serde_json::from_reader(&mut reader.by_ref().take(file_bytes)) {
            Ok(envelope) => envelope,
            Err(_) => return Ok(None),
        };
    if reader.get_ref().metadata()?.len() != file_bytes {
        return Ok(None);
    }
    Ok(validate::partition(envelope, artifact_key, expected))
}

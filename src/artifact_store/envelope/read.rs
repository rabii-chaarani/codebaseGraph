use super::*;
use std::io::{self, BufReader, Read};

// Keep physical I/O failures distinct from decoder and JSON errors (cache misses).
struct Input {
    file: io::Take<File>,
    failure: Option<io::Error>,
}

mod decode;
mod input;
use decode::decode;
pub(in crate::artifact_store) fn load_partition_file(
    file: File,
    artifact_key: &str,
    expected: &ArtifactExpectations<'_>,
    format: Format,
) -> Result<Option<GraphPartition>, NativeError> {
    let file_bytes = file.metadata()?.len();
    let mut input = Input {
        file: file.take(file_bytes),
        failure: None,
    };
    let envelope = decode(&mut input, format)?;
    if let Some(error) = input.failure {
        return Err(error.into());
    }
    if input.file.get_ref().metadata()?.len() != file_bytes {
        return Ok(None);
    }
    Ok(envelope.and_then(|v| validate::partition(v, artifact_key, expected)))
}

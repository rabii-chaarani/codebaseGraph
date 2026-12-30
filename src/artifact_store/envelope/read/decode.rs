use super::*;
pub(super) fn decode(input: &mut Input, format: Format) -> io::Result<Option<ArtifactEnvelope>> {
    let reader = BufReader::with_capacity(ARTIFACT_IO_BUFFER_BYTES, input);
    let result = if format == Format::Legacy {
        serde_json::from_reader::<_, ArtifactEnvelope>(reader)
    } else {
        let Ok(frame) = codec::Frame::open(reader) else {
            return Ok(None);
        };
        serde_json::from_reader(BufReader::with_capacity(ARTIFACT_IO_BUFFER_BYTES, frame))
    };
    match result {
        Err(e) if e.io_error_kind() == Some(io::ErrorKind::OutOfMemory) => {
            Err(io::ErrorKind::OutOfMemory.into())
        }
        _ => Ok(result.ok().filter(|v| v.format_version == format as u64)),
    }
}

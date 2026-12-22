use super::*;
pub(super) fn decode(input: &mut Input, format: Format) -> io::Result<Option<ArtifactEnvelope>> {
    let reader = BufReader::with_capacity(ARTIFACT_IO_BUFFER_BYTES, input);
    if format == Format::Legacy {
        return Ok(serde_json::from_reader::<_, ArtifactEnvelope>(reader)
            .ok()
            .filter(|v| v.format_version == format as u64));
    }
    let Ok(frame) = codec::Frame::open(reader) else {
        return Ok(None);
    };
    let buffered = BufReader::with_capacity(ARTIFACT_IO_BUFFER_BYTES, frame);
    Ok(serde_json::from_reader::<_, ArtifactEnvelope>(buffered)
        .ok()
        .filter(|v| v.format_version == ARTIFACT_FORMAT_VERSION))
}

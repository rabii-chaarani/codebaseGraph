use super::*;
pub(super) fn decode(input: &mut Input) -> io::Result<Option<ArtifactEnvelope>> {
    let mut reader = BufReader::with_capacity(ARTIFACT_IO_BUFFER_BYTES, input);
    let compressed = reader.fill_buf()?.starts_with(codec::MAGIC);
    if !compressed {
        return Ok(serde_json::from_reader::<_, ArtifactEnvelope>(reader)
            .ok()
            .filter(|v| v.format_version == 2));
    }
    let Ok(frame) = codec::Frame::open(reader) else {
        return Ok(None);
    };
    let buffered = BufReader::with_capacity(ARTIFACT_IO_BUFFER_BYTES, frame);
    Ok(serde_json::from_reader::<_, ArtifactEnvelope>(buffered)
        .ok()
        .filter(|v| v.format_version == ARTIFACT_FORMAT_VERSION))
}

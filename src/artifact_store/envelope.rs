use super::keys::hex_lower;
use crate::error::NativeError;
use crate::partition_builder::GraphPartition;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};

pub(super) const ARTIFACT_FORMAT_VERSION: u64 = 2;
pub(super) const ENVELOPE_FILE_NAME: &str = "partition.json";
pub(super) const ARTIFACT_IO_BUFFER_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone)]
pub(crate) struct ArtifactExpectations<'a> {
    pub(crate) path: &'a str,
    pub(crate) content_hash: &'a str,
    pub(crate) language: &'a str,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct ArtifactEnvelope {
    format_version: u64,
    artifact_key: String,
    partition_payload_sha256: String,
    partition: GraphPartition,
}

#[derive(Serialize)]
struct ArtifactEnvelopeRef<'a> {
    format_version: u64,
    artifact_key: &'a str,
    partition_payload_sha256: &'a str,
    partition: &'a GraphPartition,
}

#[derive(Default)]
struct DigestWriter {
    hasher: Sha256,
}

impl Write for DigestWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.hasher.update(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl DigestWriter {
    fn finish(self) -> String {
        hex_lower(self.hasher.finalize().as_ref())
    }
}

pub(super) fn load_partition_file(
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
    if envelope.format_version != ARTIFACT_FORMAT_VERSION || envelope.artifact_key != artifact_key {
        return Ok(None);
    }
    if envelope.partition.entry.path != expected.path
        || envelope.partition.entry.content_hash != expected.content_hash
        || envelope.partition.entry.language != expected.language
    {
        return Ok(None);
    }
    if envelope.partition.entry.artifact_key.as_deref() != Some(artifact_key) {
        return Ok(None);
    }
    let payload_sha256 = match partition_payload_sha256(&envelope.partition) {
        Ok(payload_sha256) => payload_sha256,
        Err(_) => return Ok(None),
    };
    if envelope.partition_payload_sha256 != payload_sha256 {
        return Ok(None);
    }
    if envelope.partition.validate_raw_rows().is_err() {
        return Ok(None);
    }
    Ok(Some(envelope.partition))
}

pub(super) fn write_envelope(
    writer: &mut impl Write,
    artifact_key: &str,
    partition_payload_sha256: &str,
    partition: &GraphPartition,
) -> Result<(), NativeError> {
    serde_json::to_writer_pretty(
        writer,
        &ArtifactEnvelopeRef {
            format_version: ARTIFACT_FORMAT_VERSION,
            artifact_key,
            partition_payload_sha256,
            partition,
        },
    )?;
    Ok(())
}

struct AcceptedWriter<'a> {
    file: &'a mut File,
    hash: Sha256,
    len: u64,
}
impl Write for AcceptedWriter<'_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let n = self.file.write(bytes)?;
        self.hash.update(&bytes[..n]);
        self.len = self
            .len
            .checked_add(n as u64)
            .ok_or(std::io::ErrorKind::InvalidData)?;
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}
pub(super) fn write_envelope_file_and_sync(
    file: &mut File,
    artifact_key: &str,
    partition_payload_sha256: &str,
    partition: &GraphPartition,
) -> Result<(u64, [u8; 32]), NativeError> {
    let accepted = AcceptedWriter {
        file,
        hash: Sha256::new(),
        len: 0,
    };
    let mut writer = BufWriter::with_capacity(ARTIFACT_IO_BUFFER_BYTES, accepted);
    write_envelope(
        &mut writer,
        artifact_key,
        partition_payload_sha256,
        partition,
    )?;
    writer.flush()?;
    writer.get_mut().file.sync_all()?;
    let accepted = writer
        .into_inner()
        .map_err(|error| NativeError::Io(error.into_error()))?;
    Ok((accepted.len, accepted.hash.finalize().into()))
}

pub(super) fn partition_payload_sha256(partition: &GraphPartition) -> Result<String, NativeError> {
    let mut writer = DigestWriter::default();
    serde_json::to_writer(&mut writer, partition)?;
    Ok(writer.finish())
}

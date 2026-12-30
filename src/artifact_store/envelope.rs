use crate::error::NativeError;
use crate::partition_builder::GraphPartition;
use serde::{Deserialize, Serialize};
use std::fs::File;

use std::io::Write;
#[derive(Default)]
struct DigestWriter {
    hasher: sha2::Sha256,
}

struct AcceptedWriter<'a> {
    file: &'a mut File,
    hash: sha2::Sha256,
    len: u64,
}

fn header(version: u64, key: &str, expected: &str) -> bool {
    matches!(version, 2 | ARTIFACT_FORMAT_VERSION) && key == expected
}

pub(crate) mod codec;
mod digest;
mod read;
mod validate;
mod write;
pub(super) use digest::partition_payload_sha256;
pub(super) use read::load_partition_file;
pub(super) use write::write_envelope_file_and_sync;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Format {
    Legacy = 2,
    Current = 3,
}
pub(super) const ARTIFACT_FORMAT_VERSION: u64 = Format::Current as u64;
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

pub(super) fn write_envelope(
    writer: &mut impl Write,
    artifact_key: &str,
    partition_payload_sha256: &str,
    partition: &GraphPartition,
) -> Result<(), NativeError> {
    codec::write(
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

#[cfg(test)]
#[test]
fn header_requires_both_key_and_format_version() {
    assert!(header(ARTIFACT_FORMAT_VERSION, "a", "a"));
    assert!(!header(ARTIFACT_FORMAT_VERSION, "b", "a"));
    assert!(!header(0, "a", "a"));
}

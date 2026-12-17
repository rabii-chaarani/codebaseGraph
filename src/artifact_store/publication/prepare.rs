use super::*;

use crate::storage::maintenance::lifecycle::origin::OriginWriter;
pub(super) fn writer(
    publication: Option<&RootPublicationLease<'_, '_>>,
    temp: &RootedDirectory,
    payload: &File,
    key_bytes: [u8; 32],
) -> Option<OriginWriter> {
    let mut origin = publication.and_then(|lease| {
        trace_origin_result!(
            "creation",
            OriginWriter::create(lease, temp, payload, key_bytes, true, true)
        )
        .ok()
    });
    if let Some(origin) = origin.as_mut() {
        let _ = trace_origin_result!("writing", origin.writing());
    }
    origin
}

pub(super) struct Input<'a> {
    key: &'a str,
    digest: String,
    partition: &'a GraphPartition,
}
pub(super) fn input<'a>(
    key: &'a str,
    partition: &'a GraphPartition,
) -> Result<Input<'a>, NativeError> {
    Ok(Input {
        key,
        digest: partition_payload_sha256(partition)?,
        partition,
    })
}
pub(super) fn write(
    input: Input<'_>,
    root: &RootedDirectory,
    temp: &RootedDirectory,
    payload: &mut File,
    origin: Option<&mut OriginWriter>,
) -> Result<(u64, [u8; 32]), NativeError> {
    let bytes = write_envelope_file_and_sync(payload, input.key, &input.digest, input.partition)?;
    temp.sync_namespace()?;
    root.sync_namespace()?;
    if let Some(origin) = origin {
        let _ = trace_origin_result!(
            "completion",
            origin.complete(temp, payload, bytes.0, bytes.1)
        );
    }
    Ok(bytes)
}

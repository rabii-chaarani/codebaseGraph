use super::*;

use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::lifecycle::origin::OriginWriter;
pub(super) struct Staged {
    pub(super) temp: RootedDirectory,
    pub(super) temp_name: String,
    pub(super) payload: File,
    pub(super) origin: Option<OriginWriter>,
    pub(super) payload_identity: FileIdentity,
    pub(super) receipt_identity: Option<FileIdentity>,
    pub(super) prepared: Result<(u64, [u8; 32]), NativeError>,
}
pub(super) fn create(
    root: &RootedDirectory,
    artifact_key: &str,
    partition: &GraphPartition,
    publication: Option<&RootPublicationLease<'_, '_>>,
) -> Result<Staged, NativeError> {
    let key_bytes = decode_key(artifact_key);
    let input = prepare::input(artifact_key, partition)?;
    let (temp_name, temp, mut payload) = temporary::create(root, artifact_key)?;
    let payload_identity = file_identity(&payload)?;
    #[cfg(test)]
    producer_hook("created", &temp);

    let mut origin = prepare::writer(publication, &temp, &payload, key_bytes);
    let receipt_identity = origin.as_ref().map(OriginWriter::receipt_identity);
    let prepared = prepare::write(input, root, &temp, &mut payload, origin.as_mut());
    #[cfg(test)]
    producer_hook("prepared", &temp);

    Ok(Staged {
        temp,
        temp_name,
        payload,
        origin,
        payload_identity,
        receipt_identity,
        prepared,
    })
}

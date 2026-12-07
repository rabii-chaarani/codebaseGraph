use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, FixedFileStamp, RootedDirectory};

use crate::storage::maintenance::lifecycle::generation_gate::files::record::read;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::format::ORIGIN_BYTES;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::model::Origin;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::name::ORIGIN_NAME;

pub(crate) fn read_origin(
    directory: &RootedDirectory,
    managed: FileIdentity,
) -> Result<(Origin, [u8; ORIGIN_BYTES], FixedFileStamp), NativeError> {
    let (_file, bytes, before) = read(directory, ORIGIN_NAME)?;
    let origin = Origin::decode(&bytes)
        .ok_or_else(|| NativeError::InvalidInput("generation_origin_unknown".into()))?;
    if origin.directory != directory.identity()
        || origin.managed != managed
        || origin.receipt != before.identity()
    {
        return Err(NativeError::InvalidInput(
            "generation_origin_incarnation_changed".into(),
        ));
    }
    Ok((origin, bytes, before))
}

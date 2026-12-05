use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, FixedFileStamp, RootedDirectory};

use crate::storage::maintenance_generation_gate::files::record::read;
use crate::storage::maintenance_generation_gate::receipts::origin::format::{
    ORIGIN_BYTES, ORIGIN_NAME,
};
use crate::storage::maintenance_generation_gate::receipts::origin::model::Origin;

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

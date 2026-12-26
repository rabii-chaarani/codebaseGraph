use super::super::directory;
use super::BoundJob;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::association::LegacyCacheCertificate;
use crate::storage::maintenance::legacy::generations_engine::{
    hash, invalid, optional_file, UNLINK,
};

pub(super) fn verify(
    bound: &mut BoundJob<'_, '_>,
    cert: LegacyCacheCertificate,
) -> Result<(), FixedControlError> {
    let control = &mut bound.verified.control;
    let Some((shard, directory)) = directory::optional_pair(&bound.job, control)? else {
        return Ok(());
    };
    let Some(mut file) = optional_file(&directory, b"partition.json")? else {
        return Ok(());
    };
    cert.stamp().recheck(&file)?;
    if hash(
        &mut file,
        cert.stamp(),
        bound.preparation.memory,
        bound.preparation.cancel,
    )? != cert.payload_digest()
    {
        return Err(invalid());
    }
    control.stamp = Some(cert.stamp());
    control.digest = cert.payload_digest();
    control.parent = Some(shard.identity());
    control.directory = Some(directory.identity());
    control.stage = UNLINK;
    Ok(())
}

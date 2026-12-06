use super::LegacyStreamReplay;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::association::{
    LegacyCacheCertificate, ReplayLegacyCertificates,
};
use crate::storage::maintenance::legacy::generations_engine::{control::Control, invalid};

pub(super) fn next(
    replay: &LegacyStreamReplay<'_>,
    control: &Control,
    memory: &CleanupMemory,
) -> Result<Option<LegacyCacheCertificate>, FixedControlError> {
    let mut selected: Option<LegacyCacheCertificate> = None;
    replay
        .replay(memory, &mut |cert| {
            if cert.loader_usable()
                && (!control.cache_started || cert.key() > control.key)
                && selected.is_none_or(|previous| cert.key() < previous.key())
            {
                selected = Some(cert);
            }
            Ok(())
        })
        .map_err(|_| invalid())?;
    Ok(selected)
}

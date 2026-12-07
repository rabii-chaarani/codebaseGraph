use super::{NativeError, WorkspaceControl, WorkspaceOwnerCapability};
use {
    crate::storage::maintenance::lifecycle::controls::invalid_control_io,
    crate::storage::maintenance::lifecycle::controls::try_begin_publication,
    crate::storage::maintenance::lifecycle::controls::PrimaryPublicationScratch,
    crate::storage::maintenance::lifecycle::controls::PAYLOAD_BYTES,
};

pub(super) fn control(
    capability: &mut WorkspaceOwnerCapability<'_, '_>,
    change: &mut impl FnMut(&mut WorkspaceControl) -> Result<(), NativeError>,
) -> Result<(), NativeError> {
    let mut publication = try_begin_publication(capability)?.ok_or_else(invalid_control_io)?;
    let mut payload = [0u8; PAYLOAD_BYTES];
    let len = publication.read_primary_control(&mut payload)?;
    let mut control =
        WorkspaceControl::decode(&payload[..len]).map_err(|_| invalid_control_io())?;
    change(&mut control)?;
    let mut scratch = PrimaryPublicationScratch::new();
    publication.publish_primary_control(&control.encode(), &mut scratch)?;
    Ok(())
}

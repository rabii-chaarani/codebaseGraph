use super::super::super::{decode_commit, invalid_control_io, COMMIT_BYTES, SELECTOR_BYTES};
use super::super::read_exact_image;
use super::{NativeError, RootPublicationLease};

pub(super) fn verify(lease: &RootPublicationLease<'_, '_>) -> Result<(), NativeError> {
    if !lease.revalidate_existing()? {
        return Err(invalid_control_io().into());
    }
    let selector = read_exact_image::<SELECTOR_BYTES>(lease.selector.file())?;
    if decode_commit(&selector[..COMMIT_BYTES], &lease.binding.incarnation).ok()
        != Some(lease.commit)
    {
        return Err(invalid_control_io().into());
    }
    Ok(())
}

use crate::error::NativeError;

use super::super::super::invalid;
use super::ArtifactUseLease;

pub(super) fn complete(mut lease: ArtifactUseLease) -> Result<ArtifactUseLease, NativeError> {
    lease.write_guarded_creation_record()?;
    let incarnation = lease.lock.coordination_incarnation()?;
    lease.lock = lease.lock.share_after_creation()?;
    verify_downgrade(&lease, incarnation)?;
    Ok(lease)
}

fn verify_downgrade(
    lease: &ArtifactUseLease,
    initial: Option<[u8; 32]>,
) -> Result<(), NativeError> {
    lease.revalidate()?;
    // The Windows downgrade may reopen the handle. Check the actual nonce.
    if lease.lock.coordination_incarnation()? != initial {
        return Err(invalid("artifact_coordination_incarnation_changed"));
    }
    Ok(())
}

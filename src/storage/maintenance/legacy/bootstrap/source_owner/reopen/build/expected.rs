use super::{LegacyClosedVersion, LegacySourceOwner};
use crate::storage::locks::{
    read_coordination_incarnation, FixedControlError, FixedControlKind as Kind,
    FixedControlProblem as Problem, FixedFileStamp,
};
use crate::storage::maintenance::legacy::guard::invalid;

pub(super) fn verify(
    owner: &LegacySourceOwner,
    version: &LegacyClosedVersion,
) -> Result<(), FixedControlError> {
    if owner.closed_version().context_digest() != version.context_digest()
        || FixedFileStamp::capture(owner.owner.file(), Kind::File)?.identity()
            != owner.binding.owner
        || read_coordination_incarnation(owner.owner.file())
            .map_err(|_| invalid(Problem::InvalidRecord))?
            != Some(owner.binding.owner_nonce)
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}

use super::super::Problem;
use super::Error;
use crate::storage::maintenance::lifecycle::ownership::legacy_coverage::ledger::identity::LedgerBinding;
use crate::storage::maintenance::lifecycle::ownership::AdministrativeCoverageAuthority;

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::advance) fn verify_authority(
    binding: &LedgerBinding,
    authority: &impl AdministrativeCoverageAuthority,
) -> Result<(), Error> {
    if !authority.is_administrative()
        || authority.directory().identity() != binding.managed
        || authority.artifact_directory().identity() != binding.artifact
        || authority.writer_identity()? != binding.writer
        || authority.artifact_use_identity()? != binding.coordination
        || authority.proposed_artifact_incarnation() != binding.nonce
    {
        return Err(Problem::Changed.into());
    }
    Ok(())
}

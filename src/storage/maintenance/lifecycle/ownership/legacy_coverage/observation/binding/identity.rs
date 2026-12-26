use super::super::Problem;
use super::{Error, ReferenceDomain, RootedDirectory};
use crate::storage::locks::{file_identity, read_coordination_incarnation};
use std::fs::File;
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::errors::native,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::ledger::identity::LedgerBinding,
};

pub(super) fn verify(
    binding: &LedgerBinding,
    domain: &ReferenceDomain,
    managed: &RootedDirectory,
    artifact: &RootedDirectory,
    use_file: &File,
) -> Result<(), Error> {
    if binding.managed != managed.identity()
        || binding.managed != domain.scope.destination
        || binding.artifact != artifact.identity()
        || binding.writer != domain.scope.writer
        || binding.coordination != file_identity(use_file).map_err(native)?
        || read_coordination_incarnation(use_file).map_err(native)? != Some(binding.nonce)
    {
        return Err(Problem::Changed.into());
    }
    Ok(())
}

use super::super::Problem;
use super::{roots::Roots, Error, ReferenceDomain};
use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::lifecycle::ownership::legacy_coverage::ledger::identity::LedgerBinding;

pub(super) fn binding(
    binding: &LedgerBinding,
    domain: &ReferenceDomain,
    roots: &Roots,
    coordination: FileIdentity,
    nonce: [u8; 32],
    scope: [u8; 32],
) -> Result<(), Error> {
    if binding.managed != roots.managed.identity()
        || binding.artifact != roots.artifact.identity()
        || binding.writer != domain.scope.writer
        || binding.coordination != coordination
        || binding.nonce != nonce
        || binding.scope != scope
    {
        return Err(Problem::Changed.into());
    }
    Ok(())
}

use super::super::Problem;
use super::{roots::Roots, Error, ReferenceDomain};
use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::lifecycle::ownership::legacy_coverage::ledger::identity::LedgerBinding;
use crate::storage::maintenance::lifecycle::ownership::legacy_coverage::ledger::Ledger;
use crate::storage::maintenance::lifecycle::ownership::legacy_coverage::COUNT;

pub(super) fn create(
    domain: &ReferenceDomain,
    roots: &Roots,
    coordination: FileIdentity,
    nonce: [u8; 32],
    scope: [u8; 32],
) -> Result<Ledger, Error> {
    let mut operation = [0; 32];
    getrandom::fill(&mut operation).map_err(|_| Error::Invalid(Problem::Changed))?;
    Ok(Ledger {
        binding: LedgerBinding {
            managed: domain.scope.destination,
            artifact: roots.artifact.identity(),
            writer: domain.scope.writer,
            coordination,
            nonce,
            scope,
        },
        operation,
        index: 0,
        ids: [FileIdentity::from_fixed_words(0, 0); COUNT],
    })
}

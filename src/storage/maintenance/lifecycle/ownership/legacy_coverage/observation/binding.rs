pub(super) mod current;
use super::Problem;
mod identity;

use super::{Error, ReferenceDomain, RootedDirectory};
use std::fs::File;
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::binding::scope_digest,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::controls::verify_birth,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::ledger_file::LedgerState,
};

pub(super) fn verify(
    domain: &ReferenceDomain,
    managed: &RootedDirectory,
    artifact: &RootedDirectory,
    state: &LedgerState,
) -> Result<File, Error> {
    let use_file = artifact.open_readonly_file(b".use.lock")?;
    let scope = scope_digest(domain)?;
    let ledger = &state.ledger;
    identity::verify(&ledger.binding, domain, managed, artifact, &use_file)?;
    if ledger.binding.scope != scope || ledger.operation.iter().all(|byte| *byte == 0) {
        return Err(Problem::Changed.into());
    }
    verify_birth(&state.file, ledger.operation)?;
    Ok(use_file)
}

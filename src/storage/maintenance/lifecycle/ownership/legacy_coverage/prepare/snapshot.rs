pub(super) mod roots;
mod seed;
pub(super) mod state;
mod verify;

use super::Problem;
use super::{Error, ReferenceDomain};
use std::fs::File;
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::binding::scope_digest,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::binding::Coordination,
};

pub(super) fn observe(
    domain: &ReferenceDomain,
    roots: &roots::Roots,
    use_file: &File,
    read: &mut [u8; 4096],
) -> Result<state::Observed, Error> {
    let coordination = Coordination::observe(use_file)?;
    let nonce = coordination.incarnation.ok_or(Problem::Changed)?;
    let scope = scope_digest(domain)?;
    let observed = state::open(domain, roots, coordination.identity, nonce, scope, read)?;
    verify::binding(
        &observed.ledger.binding,
        domain,
        roots,
        coordination.identity,
        nonce,
        scope,
    )?;
    Ok(observed)
}

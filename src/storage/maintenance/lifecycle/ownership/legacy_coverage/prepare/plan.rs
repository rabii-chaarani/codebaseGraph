mod epoch;
mod pending;

use super::{snapshot::roots::Roots, Error, ReferenceDomain};
use crate::storage::maintenance::collection::budget::ReservedBytes;
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::ledger::Ledger,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::Step,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::BYTES,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::COUNT,
};

pub(super) struct Plan {
    pub(super) ledger: Ledger,
    pub(super) next: [u8; BYTES],
    pub(super) len: usize,
    pub(super) step: Step,
}

pub(super) fn choose(
    domain: &ReferenceDomain,
    roots: &Roots,
    ledger: Ledger,
    seed: bool,
    read: &mut [u8; 4096],
    image: &mut ReservedBytes,
) -> Result<Plan, Error> {
    let next = ledger.encode();
    let mut plan = Plan {
        ledger,
        next,
        len: 0,
        step: Step::Seed,
    };
    if !seed {
        plan.step = if ledger.index == COUNT {
            epoch::done(domain, &roots.artifact)?
        } else {
            pending::next(domain, roots, &mut plan, read, image.as_mut_slice())?
        };
    }
    Ok(plan)
}

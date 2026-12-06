use crate::storage::locks::FixedControlProblem as Problem;
mod artifact;
mod controls;
mod gate;
mod workspace;

use super::ledger::Ledger;
use crate::storage::locks::{FileIdentity, FixedControlError as Error};
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;

pub(super) fn object_image(
    domain: &ReferenceDomain,
    ledger: Ledger,
    own: FileIdentity,
    index: usize,
    out: &mut [u8],
) -> Result<usize, Error> {
    match index {
        0..=4 => controls::artifact_control(ledger, index, out),
        5 => artifact::cohort(ledger, out),
        6 | 11 => Ok(artifact::coordination(ledger, out)),
        7..=10 => workspace::image(ledger, index, out),
        12..=15 => gate::image(domain, ledger, own, index, out),
        16..=18 => Ok(0),
        19 => artifact::epoch(domain, ledger, out),
        _ => Err(Problem::Changed.into()),
    }
}

fn copy_bytes(bytes: &[u8], out: &mut [u8]) -> usize {
    out[..bytes.len()].copy_from_slice(bytes);
    bytes.len()
}

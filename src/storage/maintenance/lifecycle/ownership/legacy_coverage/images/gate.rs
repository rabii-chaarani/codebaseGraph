use super::Problem;
mod binding;

use super::{
    controls::{selector, slot},
    Error, FileIdentity, Ledger, ReferenceDomain,
};
use crate::storage::maintenance::lifecycle::generation_gate::gate::state::legacy_bootstrap_idle_image;

pub(super) fn image(
    domain: &ReferenceDomain,
    ledger: Ledger,
    own: FileIdentity,
    index: usize,
    out: &mut [u8],
) -> Result<usize, Error> {
    match index {
        12 => slot(out, &ledger.binding.nonce, &legacy_bootstrap_idle_image()),
        13 => slot(out, &ledger.binding.nonce, b""),
        14 => selector(out, &ledger.binding.nonce, &legacy_bootstrap_idle_image()),
        15 => binding::image(domain, ledger, own, out),
        _ => Err(Problem::Changed.into()),
    }
}

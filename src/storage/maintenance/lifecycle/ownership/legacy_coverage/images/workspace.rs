use super::Problem;
use super::{
    controls::{publication, selector, slot},
    Error, Ledger,
};
use crate::storage::maintenance::lifecycle::workspace_gate::legacy_bootstrap_idle_image;

pub(super) fn image(ledger: Ledger, index: usize, out: &mut [u8]) -> Result<usize, Error> {
    match index {
        7 => slot(out, &ledger.binding.nonce, &legacy_bootstrap_idle_image()),
        8 => slot(out, &ledger.binding.nonce, b""),
        9 => selector(out, &ledger.binding.nonce, &legacy_bootstrap_idle_image()),
        10 => publication(
            out,
            ledger,
            [ledger.ids[7], ledger.ids[8]],
            ledger.ids[9],
            ledger.ids[6],
        ),
        _ => Err(Problem::Changed.into()),
    }
}

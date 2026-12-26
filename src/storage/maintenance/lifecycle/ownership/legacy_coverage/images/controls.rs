use super::Problem;
mod codec;

pub(super) use self::codec::{publication, selector, slot};

use super::{Error, Ledger};

pub(super) fn artifact_control(
    ledger: Ledger,
    index: usize,
    out: &mut [u8],
) -> Result<usize, Error> {
    match index {
        0 => slot(out, &ledger.binding.nonce, b"CGBUILD1"),
        1 => slot(out, &ledger.binding.nonce, b""),
        2 => selector(out, &ledger.binding.nonce, b"CGBUILD1"),
        3 => Ok(0),
        4 => publication(
            out,
            ledger,
            [ledger.ids[0], ledger.ids[1]],
            ledger.ids[2],
            ledger.ids[3],
        ),
        _ => Err(Problem::Changed.into()),
    }
}

mod birth;

use super::{Error, Ledger, ReferenceDomain};
use std::fs::File;
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::control_image::read_matching_prefix,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::images::object_image,
};

pub(super) fn verify(
    domain: &ReferenceDomain,
    ledger: &Ledger,
    index: usize,
    file: &File,
    read: &mut [u8; 4096],
    expected: &mut [u8; 4096],
) -> Result<bool, Error> {
    let stamp = birth::verify(ledger, index, file)?;
    let len = object_image(domain, *ledger, stamp.identity(), index, expected)?;
    let found = read_matching_prefix(file, read, &expected[..len], index < ledger.index)?;
    // The complete binding is activation, even before ledger acknowledgement.
    if index == 15 && found == len {
        return Ok(false);
    }
    stamp.recheck(file)?;
    Ok(true)
}

mod image;

use super::{Error, ReferenceDomain, RootedDirectory};
use std::io;
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::ledger::Ledger,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::names::NAMES,
};

pub(super) fn verify(
    domain: &ReferenceDomain,
    ledger: &Ledger,
    managed: &RootedDirectory,
    read: &mut [u8; 4096],
) -> Result<bool, Error> {
    let mut expected = [0; 4096];
    for (index, name) in NAMES.iter().enumerate().take(16).skip(11) {
        let file = match managed.open_readonly_file(name) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound && index >= ledger.index => {
                continue
            }
            Err(error) => return Err(error.into()),
        };
        if !image::verify(domain, ledger, index, &file, read, &mut expected)? {
            return Ok(false);
        }
    }
    Ok(true)
}

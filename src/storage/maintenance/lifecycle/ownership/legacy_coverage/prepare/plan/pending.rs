mod image;

use super::{Error, Plan, ReferenceDomain, Roots, Step};
use std::io;
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::names::parent,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::names::NAMES,
};

pub(super) fn next(
    domain: &ReferenceDomain,
    roots: &Roots,
    plan: &mut Plan,
    read: &mut [u8; 4096],
    expected: &mut [u8],
) -> Result<Step, Error> {
    let index = plan.ledger.index;
    let parent = parent(index, &roots.managed, &roots.artifact);
    match parent.open_readonly_file(NAMES[index]) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Step::Create),
        Err(error) => Err(error.into()),
        Ok(file) => image::next(domain, plan, &file, read, expected),
    }
}

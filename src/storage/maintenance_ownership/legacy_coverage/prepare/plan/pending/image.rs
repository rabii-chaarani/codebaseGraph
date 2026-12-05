use super::{Error, Plan, ReferenceDomain, Step};
use crate::storage::locks::{FixedControlKind as Kind, FixedFileStamp};
use crate::storage::maintenance_ownership::legacy_coverage::{
    control_image::read_matching_prefix, controls, images::object_image,
};
use std::fs::File;

pub(super) fn next(
    domain: &ReferenceDomain,
    plan: &mut Plan,
    file: &File,
    read: &mut [u8; 4096],
    expected: &mut [u8],
) -> Result<Step, Error> {
    let stamp = FixedFileStamp::capture(file, Kind::File)?;
    let index = plan.ledger.index;
    controls::verify_birth(file, plan.ledger.operation)?;
    plan.len = object_image(domain, plan.ledger, stamp.identity(), index, expected)?;
    let found = read_matching_prefix(file, read, &expected[..plan.len], false)?;
    if found != plan.len {
        return Ok(Step::Fill(stamp));
    }
    plan.ledger.ids[index] = stamp.identity();
    plan.ledger.index += 1;
    plan.next = plan.ledger.encode();
    Ok(Step::Acknowledge(stamp))
}

use super::{
    plan,
    snapshot::{roots::Roots, state::Observed},
    CleanupMemory, Error, MemoryBox, PreparedLegacyCoverage, ReferenceDomain,
};
use {
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};

pub(super) fn prepare(
    domain: &ReferenceDomain,
    roots: &Roots,
    observed: Observed,
    floor: MemoryReservation,
    read: &mut [u8; 4096],
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedLegacyCoverage>, Error> {
    let mut image = reserve_image(memory)?;
    let plan = plan::choose(
        domain,
        roots,
        observed.ledger,
        observed.expected.is_none(),
        read,
        &mut image,
    )?;
    let prepared = PreparedLegacyCoverage {
        ledger: plan.ledger,
        expected: observed.expected,
        next: plan.next,
        image,
        len: plan.len,
        step: plan.step,
        _floor: floor,
    };
    MemoryBox::new(prepared, memory).map_err(Error::Resource)
}

fn reserve_image(memory: &CleanupMemory) -> Result<ReservedBytes, Error> {
    let image = memory
        .reserve(4096)
        .map_err(Error::Resource)?
        .bytes(4096)
        .map_err(Error::Resource)?;
    Ok(image)
}

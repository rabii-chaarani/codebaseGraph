use super::{NativeError, ParentRunScope, ReferenceDomain};
use crate::storage::locks::LockMode;

mod record;

pub(super) use record::write as record;

pub(in crate::storage::maintenance::lifecycle::controls) fn admitted(
    kind: u8,
    parent: Option<&ParentRunScope>,
    domain: &ReferenceDomain,
) -> Result<bool, NativeError> {
    let Some(parent) = parent else {
        return Ok(kind != 3);
    };
    let registration = parent.registration();
    if !registration.revalidate()?
        || !registration.domain.same_scope(domain)
        || !parent.owner().verifies(
            &registration.startup.root.join("lease.lock"),
            LockMode::Exclusive,
        )?
    {
        return Ok(false);
    }
    registration.startup_binding().check_building()?;
    Ok(true)
}

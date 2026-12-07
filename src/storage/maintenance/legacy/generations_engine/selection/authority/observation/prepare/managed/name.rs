use super::{FixedControlError, ObservedScope, Search};
use crate::storage::maintenance::legacy::generations_engine::selection::site::generation;
use {
    crate::storage::maintenance::legacy::bootstrap::observe_legacy_member_name,
    crate::storage::maintenance::legacy::bootstrap::observe_legacy_source_version,
};

pub(super) fn update(
    search: &Search<'_>,
    observed: &mut ObservedScope,
) -> Result<(), FixedControlError> {
    let Some((actual, len)) = observe_legacy_member_name(&mut observed.scope, search.memory)?
    else {
        return Ok(());
    };
    let len = usize::from(len);
    if actual != observed.active.name || len != observed.active.len {
        observed.active.name = actual;
        observed.active.len = len;
        observed.site.member = generation(&observed.site.storage, &actual[..len])?;
        observed.reopen_scope(search)?;
        observed.version = observe_legacy_source_version(&mut observed.scope, search.memory)?;
    }
    Ok(())
}

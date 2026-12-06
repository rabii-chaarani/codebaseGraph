use super::{FixedControlError, ObservedScope, Search};
use crate::storage::maintenance_legacy_bootstrap::{
    observe_legacy_member_name, observe_legacy_source_version,
};
use crate::storage::maintenance_legacy_generations_engine::selection::site::generation;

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

use super::{source, ActiveSource, ObservedScope, Search, Site};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::generations_engine::LegacyNativeScope;

mod direct;
mod managed;
mod validate;

pub(in super::super) fn prepare(
    search: &Search<'_>,
    active: ActiveSource,
    site: Site,
) -> Result<Option<ObservedScope>, FixedControlError> {
    let mut observed = source::observe(search, active, site)?;
    match search.mode {
        LegacyNativeScope::ManagedGeneration => managed::reconcile(search, &mut observed)?,
        LegacyNativeScope::DefaultDirect => direct::reconcile(search, &mut observed)?,
    }
    Ok(validate::usable(search.mode, &observed).then_some(observed))
}

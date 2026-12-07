use super::{ActiveSource, MemoryBox, ObservedScope, PreparedLegacyScope, Search, Site};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::bootstrap::observe_legacy_source_version;
pub(in crate::storage::maintenance::legacy::generations_engine) mod scope;
use scope::scope_box;

pub(super) fn observe(
    search: &Search<'_>,
    active: ActiveSource,
    site: Site,
) -> Result<ObservedScope, FixedControlError> {
    let mut scope = open(search, &site)?;
    let recovering = scope.refresh_publication_recovery(search.memory, None)?;
    let version = if recovering {
        None
    } else {
        observe_legacy_source_version(&mut scope, search.memory)?
    };
    Ok(ObservedScope {
        scope,
        active,
        site,
        version,
        recovering,
    })
}

impl ObservedScope {
    pub(super) fn reopen_scope(&mut self, search: &Search<'_>) -> Result<(), FixedControlError> {
        self.scope = open(search, &self.site)?;
        Ok(())
    }
}

fn open(
    search: &Search<'_>,
    site: &Site,
) -> Result<MemoryBox<PreparedLegacyScope>, FixedControlError> {
    scope_box(
        search.target,
        search.binding,
        search.mode,
        &site.storage,
        &site.member,
        &site.artifact,
        search.memory,
    )
}

use super::{FixedControlError, ObservedScope, Search};
use crate::storage::inventory::default_direct;
use crate::storage::layout::direct::bundle::artifact_root_for;
use crate::storage::locks::path_identity;

pub(super) fn reconcile(
    search: &Search<'_>,
    observed: &mut ObservedScope,
) -> Result<(), FixedControlError> {
    let Some(version) = observed.version.or(observed.active.version) else {
        return Ok(());
    };
    if path_identity(&observed.site.artifact).ok() == Some(version.cache_identity()) {
        return Ok(());
    }
    let pair = default_direct(search.target);
    let keyed = artifact_root_for(&pair.database, &pair.manifest);
    let conventional = search.target.state_root.join("artifacts");
    if let Some(actual) = [keyed, conventional]
        .into_iter()
        .find(|path| path_identity(path).ok() == Some(version.cache_identity()))
    {
        observed.site.artifact = actual;
        observed.reopen_scope(search)?;
        observed.recovering = observed
            .scope
            .refresh_publication_recovery(search.memory, None)?;
    }
    Ok(())
}

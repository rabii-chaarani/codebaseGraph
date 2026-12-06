use super::{LegacyNativeScope, ObservedScope};

pub(super) fn usable(mode: LegacyNativeScope, observed: &ObservedScope) -> bool {
    if observed.recovering {
        return true;
    }
    if mode == LegacyNativeScope::DefaultDirect
        && observed.version.is_none()
        && (!observed.scope.database_path().is_file() || !observed.scope.manifest_path().is_file())
    {
        return false;
    }
    observed.active.version.is_none_or(|source| {
        observed
            .version
            .is_some_and(|version| version.same_job_source(&source))
    })
}

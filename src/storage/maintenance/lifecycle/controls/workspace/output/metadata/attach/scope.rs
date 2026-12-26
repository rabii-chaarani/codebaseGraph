use super::{FreshLifecycleFile, Path};
use crate::error::NativeError;
use {
    crate::storage::maintenance::lifecycle::controls::workspace::output::metadata::names,
    crate::storage::maintenance::lifecycle::controls::workspace::output::metadata::names::ControlName,
};
use {
    crate::storage::maintenance::lifecycle::controls::WorkspaceOutputBinding,
    crate::storage::maintenance::lifecycle::controls::WorkspaceOutputLease,
};

mod binding;

pub(super) struct Tracking {
    pub(super) scope: WorkspaceOutputLease,
    pub(super) binding: WorkspaceOutputBinding,
    pub(super) intended: ControlName,
}

pub(super) fn prepare(
    fresh: &FreshLifecycleFile,
    final_path: &Path,
) -> Result<Option<Tracking>, NativeError> {
    let path = fresh.path();
    if path.parent() != final_path.parent() {
        return Ok(None);
    }
    let Some(scope) = WorkspaceOutputLease::acquire(path)? else {
        return Ok(None);
    };
    let Some(original) = names::parse(path) else {
        return Ok(None);
    };
    let Some(intended) = names::parse(final_path) else {
        return Ok(None);
    };
    let Some(binding) = binding::create(fresh, &scope, original)? else {
        return Ok(None);
    };
    Ok(Some(Tracking {
        scope,
        binding,
        intended,
    }))
}

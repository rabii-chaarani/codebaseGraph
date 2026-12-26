use crate::error::NativeError;
use crate::storage::locks::{path_identity, FileIdentity};
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ManagedFault {
    None,
    PointerAfterRename,
    MandatorySync,
    GenerationScan,
}
thread_local! { static MANAGED_FAULT: std::cell::Cell<ManagedFault> = const { std::cell::Cell::new(ManagedFault::None) }; }
thread_local! {
    static MANAGED_POST_PUBLICATION: std::cell::Cell<Option<fn(&Path)>> = const { std::cell::Cell::new(None) };
}
pub(crate) fn set_managed_cleanup_hook(hook: fn(&Path)) {
    MANAGED_POST_PUBLICATION.with(|value| value.set(Some(hook)));
}
static SCOPED_MANAGED_SYNC_FAULT: std::sync::Mutex<Option<FileIdentity>> =
    std::sync::Mutex::new(None);
pub(crate) struct ScopedManagedSyncFault(Option<FileIdentity>);
impl Drop for ScopedManagedSyncFault {
    fn drop(&mut self) {
        *SCOPED_MANAGED_SYNC_FAULT
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = self.0;
    }
}
pub(crate) fn inject_scoped_managed_sync_fault(
    root: &Path,
) -> Result<ScopedManagedSyncFault, NativeError> {
    let identity = path_identity(root)?;
    let mut current = SCOPED_MANAGED_SYNC_FAULT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let previous = current.replace(identity);
    Ok(ScopedManagedSyncFault(previous))
}

pub(crate) struct ManagedFaultReset(ManagedFault);
impl Drop for ManagedFaultReset {
    fn drop(&mut self) {
        MANAGED_FAULT.with(|f| f.set(self.0));
    }
}
pub(crate) fn inject_managed_fault(fault: ManagedFault) -> ManagedFaultReset {
    ManagedFaultReset(MANAGED_FAULT.with(|f| f.replace(fault)))
}
pub(super) fn managed_fault(fault: ManagedFault) -> Result<(), NativeError> {
    if MANAGED_FAULT.with(|f| f.get()) == fault {
        Err(std::io::Error::other(match fault {
            ManagedFault::MandatorySync => "injected mandatory managed sync failure",
            _ => "injected generation-only scan failure",
        })
        .into())
    } else {
        Ok(())
    }
}

pub(super) fn run_post_publication_hook(path: &Path) {
    MANAGED_POST_PUBLICATION.with(|hook| {
        if let Some(hook) = hook.take() {
            hook(path);
        }
    });
}

pub(super) fn has_pointer_rename_fault() -> bool {
    MANAGED_FAULT.with(|fault| fault.get()) == ManagedFault::PointerAfterRename
}

pub(super) fn check_root_sync_fault(root: &Path) -> Result<(), NativeError> {
    if SCOPED_MANAGED_SYNC_FAULT
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .is_some_and(|identity| path_identity(root).ok() == Some(identity))
    {
        return Err(std::io::Error::other("injected mandatory managed sync failure").into());
    }
    managed_fault(ManagedFault::MandatorySync)
}

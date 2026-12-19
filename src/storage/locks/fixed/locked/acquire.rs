use super::{File, FixedControlError, FixedLockedFile, LockMode};
use crate::storage::locks::native_lock::is_lock_contended;
use fs2::FileExt;

impl FixedLockedFile {
    pub(crate) fn try_lock(file: File, mode: LockMode) -> Result<Option<Self>, FixedControlError> {
        let result = match mode {
            LockMode::Shared => FileExt::try_lock_shared(&file),
            LockMode::Exclusive => FileExt::try_lock_exclusive(&file),
        };
        match result {
            Ok(()) => Ok(Some(Self {
                file,
                mode,
                _same_thread: std::marker::PhantomData,
            })),
            Err(error) if is_lock_contended(&error) => {
                #[cfg(test)]
                trace_contention(&file, mode);
                Ok(None)
            }
            Err(error) => Err(error.into()),
        }
    }
}

#[cfg(test)]
fn trace_contention(file: &File, mode: LockMode) {
    use crate::storage::locks::file_identity;

    if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
        eprintln!(
            "cleanup control lock contended: identity={:?} mode={}",
            file_identity(file),
            if mode == LockMode::Exclusive {
                "exclusive"
            } else {
                "shared"
            }
        );
    }
}

impl Drop for FixedLockedFile {
    fn drop(&mut self) {
        let _ = FileExt::unlock(&self.file);
    }
}

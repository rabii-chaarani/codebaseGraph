use super::{File, FixedControlError, FixedLockedFile, LockMode};
use crate::storage::locks::native_lock::{release, try_acquire, LockAttempt};

impl FixedLockedFile {
    pub(crate) fn try_lock(file: File, mode: LockMode) -> Result<Option<Self>, FixedControlError> {
        match try_acquire(&file, mode)? {
            LockAttempt::Acquired => Ok(Some(Self {
                file,
                mode,
                _same_thread: std::marker::PhantomData,
            })),
            LockAttempt::Contended => {
                #[cfg(test)]
                trace_contention(&file, mode);
                Ok(None)
            }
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
        let _ = release(&self.file);
    }
}

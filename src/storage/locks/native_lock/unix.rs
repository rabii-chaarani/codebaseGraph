use super::{acquire, io, File, LockMode};

pub(in crate::storage::locks) fn share_after_creation(file: &File) -> io::Result<LockMode> {
    acquire(file, LockMode::Shared)?;
    Ok(LockMode::Shared)
}

#[cfg(test)]
pub(in crate::storage::locks) fn finish_direct_read(file: &File) -> io::Result<LockMode> {
    acquire(file, LockMode::Shared)?;
    Ok(LockMode::Shared)
}

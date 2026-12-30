use super::{acquire, io, release, File, LockMode};

pub(in crate::storage::locks) fn share_after_creation(file: &File) -> io::Result<LockMode> {
    // LockFileEx layers locks. Only fresh, durable creation permits this gap.
    release(file)?;
    acquire(file, LockMode::Shared)?;
    Ok(LockMode::Shared)
}

#[cfg(test)]
pub(in crate::storage::locks) fn finish_direct_read(_file: &File) -> io::Result<LockMode> {
    // D04: LockFileEx would layer a second lock. Preserve continuous writer exclusion.
    Ok(LockMode::Exclusive)
}

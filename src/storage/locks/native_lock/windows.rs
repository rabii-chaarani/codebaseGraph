use super::{io, File, LockMode};

pub(in crate::storage::locks) fn finish_direct_read(_file: &File) -> io::Result<LockMode> {
    // D04: LockFileEx would layer a second lock. Preserve continuous writer exclusion.
    Ok(LockMode::Exclusive)
}

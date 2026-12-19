use super::{io, File, LockMode};
use fs2::FileExt;

pub(in crate::storage::locks) fn finish_direct_read(file: &File) -> io::Result<LockMode> {
    FileExt::lock_shared(file)?;
    Ok(LockMode::Shared)
}

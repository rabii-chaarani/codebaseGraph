#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
mod unsupported;
#[cfg(windows)]
mod windows;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod xattr;

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
use self::unsupported as platform;
#[cfg(windows)]
use self::windows as platform;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use self::xattr as platform;
use std::{fs::File, io};

/// Creation-only physical file nonce. Metadata is outside primary CSV/JSON
/// bytes, survives chmod, and prevents numeric inode ABA from adopting a new
/// untagged file. Unsupported filesystems remain optional/untracked.
pub(crate) fn set_created_file_nonce(file: &File, nonce: &[u8; 32]) -> io::Result<()> {
    platform::create(file, nonce)?;
    file.sync_all()
}

/// Replace only an existing, exactly matched creation nonce while the caller
/// retains its actual source/owner exclusion.
pub(crate) fn replace_created_file_nonce(
    file: &File,
    expected: &[u8; 32],
    next: &[u8; 32],
) -> io::Result<()> {
    verify_nonce(file, expected)?;
    platform::replace(file, next)?;
    verify_nonce(file, next)?;
    file.sync_all()
}

pub(crate) fn created_file_nonce(file: &File) -> io::Result<Option<[u8; 32]>> {
    platform::created_file_nonce(file)
}

fn verify_nonce(file: &File, expected: &[u8; 32]) -> io::Result<()> {
    if created_file_nonce(file)? != Some(*expected) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(())
}

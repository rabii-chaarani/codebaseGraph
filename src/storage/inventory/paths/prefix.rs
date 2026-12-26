use std::fs::Metadata;
use std::io;
use std::path::{Path, PrefixComponent};

// A disk prefix needs a RootDir. A complete verbatim UNC root can be
// represented by the prefix alone when it has no trailing slash.
#[cfg(windows)]
pub(super) fn check(
    value: PrefixComponent<'_>,
    last: bool,
    path: &Path,
    metadata: &mut impl FnMut(&Path) -> io::Result<Metadata>,
) -> Option<bool> {
    use std::path::Prefix;

    match value.kind() {
        Prefix::Disk(_) | Prefix::VerbatimDisk(_) => last.then_some(false),
        Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share)
            if !server.is_empty() && !share.is_empty() =>
        {
            last.then(|| metadata(path).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink()))
        }
        _ => Some(false),
    }
}

#[cfg(not(windows))]
pub(super) fn check(
    _: PrefixComponent<'_>,
    _: bool,
    _: &Path,
    _: &mut impl FnMut(&Path) -> io::Result<Metadata>,
) -> Option<bool> {
    None
}

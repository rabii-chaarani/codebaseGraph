use std::fs::Metadata;
use std::io;
use std::path::{Component, Path, PathBuf};

pub(super) fn check(
    part: Component<'_>,
    prefix: &mut PathBuf,
    metadata: &mut impl FnMut(&Path) -> io::Result<Metadata>,
) -> bool {
    match part {
        Component::CurDir => return true,
        Component::ParentDir => {
            if !metadata(prefix).is_ok_and(|entry| entry.is_dir()) || !prefix.pop() {
                return false;
            }
        }
        _ => prefix.push(part),
    }
    metadata(prefix).is_ok_and(|entry| !entry.file_type().is_symlink())
}

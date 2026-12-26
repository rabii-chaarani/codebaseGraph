use std::fs::{self, Metadata};
use std::path::{Component, Path, PathBuf};

mod component;
mod equality;
mod prefix;

pub(super) use equality::physically_within;
pub(crate) use equality::same_physical_path;

// Check every existing component: leaf checks alone allow symlinked ancestors.
pub(crate) fn real_path(path: &Path) -> bool {
    real_path_with_metadata(path, |path| fs::symlink_metadata(path))
}

pub(super) fn real_path_with_metadata(
    path: &Path,
    mut metadata: impl FnMut(&Path) -> std::io::Result<Metadata>,
) -> bool {
    if !path.is_absolute() {
        return false;
    }
    let mut prefix = PathBuf::new();
    let mut components = path.components().peekable();
    while let Some(part) = components.next() {
        if let Component::Prefix(value) = part {
            prefix.push(part);
            if let Some(answer) =
                prefix::check(value, components.peek().is_none(), &prefix, &mut metadata)
            {
                return answer;
            }
        } else if !component::check(part, &mut prefix, &mut metadata) {
            return false;
        }
    }
    true
}

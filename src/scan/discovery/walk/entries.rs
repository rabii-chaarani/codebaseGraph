use super::{relative_path, Path, SourceSelection};
use walkdir::WalkDir;

pub(super) fn entries<'a>(
    root: &'a Path,
    selection: &'a SourceSelection<'_>,
) -> impl Iterator<Item = walkdir::Result<walkdir::DirEntry>> + 'a {
    WalkDir::new(root)
        .min_depth(1)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(move |entry| {
            !entry.file_type().is_dir()
                || relative_path(entry.path(), root)
                    .is_ok_and(|path| selection.should_descend(&path))
        })
}

use std::{
    fs,
    path::{Path, PathBuf},
};

pub(crate) fn all_files_under(root: &Path) -> Vec<PathBuf> {
    walk(root, |_| true)
}

pub(crate) fn files_under(root: &Path) -> Vec<PathBuf> {
    walk(root, |path| {
        !matches!(
            path.file_name().and_then(|item| item.to_str()),
            Some(".git" | "target" | ".codebaseGraph" | ".kwiki")
        )
    })
}

fn walk(root: &Path, include: fn(&Path) -> bool) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let Ok(entries) = fs::read_dir(root) else {
        return files;
    };
    for entry in entries.flatten() {
        let path = entry.path();

        if !include(&path) {
            continue;
        }
        if path.is_dir() {
            files.extend(walk(&path, include));
        } else {
            files.push(path);
        }
    }
    files
}

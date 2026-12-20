use std::{fs, path::Path};
pub(super) fn count(storage: &Path, categories: &[&str]) -> usize {
    categories
        .iter()
        .filter_map(|name| fs::read_dir(storage.join(name)).ok())
        .flatten()
        .map(|entry| {
            fs::read_dir(entry.unwrap().path().join(".workspace-origins"))
                .map(|entries| entries.count())
                .unwrap_or(0)
        })
        .sum::<usize>()
}

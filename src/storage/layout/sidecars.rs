use std::path::{Path, PathBuf};

pub(crate) const DIRECT_DB_SIDECAR_SUFFIXES: &[&str] = &[
    "wal",
    "tmp",
    "lock",
    "search.meta.json",
    "search.lexicon.bin",
    "search.postings.bin",
    "search.doc_lengths.bin",
    "search.documents.bin",
    "search.document_offsets.bin",
];

pub(crate) fn direct_bundle_paths(base: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::with_capacity(DIRECT_DB_SIDECAR_SUFFIXES.len() + 1);
    paths.push(base.to_path_buf());
    for suffix in DIRECT_DB_SIDECAR_SUFFIXES {
        paths.push(PathBuf::from(format!("{}.{}", base.display(), suffix)));
    }
    paths
}

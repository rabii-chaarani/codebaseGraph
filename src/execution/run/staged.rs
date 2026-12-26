use super::*;

#[derive(Default)]
pub(super) struct Entries {
    pub(super) materialized: BTreeMap<String, ManifestEntry>,
    pub(super) rebuilt: BTreeMap<String, ManifestEntry>,
    pub(super) seconds: f64,
    pub(super) events: progress::Progress,
}
pub(super) struct Staged {
    pub(super) entries: Entries,
    pub(super) rows: staging_writer::StagingResult,
    pub(super) parse_bytes: u64,
    pub(super) reused: usize,
    pub(super) rebuilt: usize,
}

use super::*;

#[derive(Default)]
pub(super) struct Planned {
    pub(super) diagnostics: Vec<String>,
    pub(super) parse_seconds: f64,
    pub(super) graph_build_seconds: f64,
    pub(super) entries: BTreeMap<String, ManifestEntry>,
    pub(super) transient: Vec<Option<crate::artifact_store::TransientPartition>>,
    pub(super) parsed: BTreeSet<String>,
    pub(super) reused: usize,
    pub(super) rebuilt: usize,
    pub(super) high_water: u64,
}

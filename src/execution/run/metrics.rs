#[derive(Default)]
pub(super) struct Metrics {
    pub(super) backend: Option<crate::protocol::SearchBackendMetadata>,
    pub(super) spill: u64,
    pub(super) search: Option<u64>,
    pub(super) database: u64,
}

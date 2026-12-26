use super::input::source::{Input, Source};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::json::MaintenanceJsonReader,
    crate::storage::maintenance::inspection::validation::Span,
};

pub(super) struct Parser<'a> {
    pub(super) source: &'a Source<'a>,
    pub(super) reader: MaintenanceJsonReader<Input<'a>>,
    pub(super) memory: &'a CleanupMemory,
    pub(super) cancel: &'a dyn Fn() -> bool,
    pub(super) key: [u8; 66],
    pub(super) context: Option<[Span; 4]>,
}

use super::NativePrimitiveMetadata;
use crate::storage::maintenance::inspection::validation::Span;

mod group;
mod node_tables;
mod scan;
mod table;

pub(super) use scan::trace_native_metadata43;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NativeMetadataEvent {
    Table {
        id: u64,
        groups: u64,
    },
    Group {
        table: u64,
        group: u64,
        columns: u64,
        rows: u64,
        start: u64,
    },
    Chunk {
        table: u64,
        group: u64,
        column: u64,
        segment: u64,
        logical: u8,
        physical: u8,
        metadata: NativePrimitiveMetadata,
    },
    Index {
        table: u64,
        name: Span,
        kind: Span,
        column: u32,
        key_type: u8,
        primary: bool,
        builtin: bool,
        storage_bytes: u64,
    },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct NativeMetadataTraceFacts {
    pub(super) tables: u64,
    pub(super) groups: u64,
    pub(super) chunks: u64,
    pub(super) indexes: u64,
    pub(super) consumed_bytes: u64,
}

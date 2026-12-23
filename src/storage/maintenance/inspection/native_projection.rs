//! Finite native format facts only. These do not certify a producer profile,
//! database origin, loader usability, source stability or retirement authority.
use crate::storage::maintenance::collection::budget::CleanupMemory;
use {
    crate::storage::maintenance::inspection::validation::ByteSource,
    crate::storage::maintenance::inspection::validation::ValidationIssue,
};

mod catalog;
mod chunks;
mod columns;
mod compression;
mod cursor;
mod header;
mod logical_metadata;
mod metadata;
mod page_cache;
mod page_io;
mod page_range;
mod scalar;
mod selected;
mod strings;
mod version_cursor;
mod version_frames;

pub(crate) use catalog::trace_native_catalog43;
use columns::{check_selected_segment_ranges, ColumnCursor, StringSegment};
use cursor::CatalogCursor;
#[cfg(test)]
use header::HEADER_BYTES;
pub(crate) use header::{matches_checkpoint, scan_native_header43};
use logical_metadata::metadata_canonical_key;
use metadata::trace_native_metadata43;
#[cfg(test)]
use metadata::NativeMetadataEvent;
use page_cache::NativeDataScratch;
use page_range::{check_range, INVALID_PAGE, PAGE_BYTES};
use scalar::{scalar, unsigned_bounds};
pub(crate) use selected::scan_native_selected43;
use strings::{logical_matches, validate_logical_utf8, RowStringSource};
pub(crate) use strings::{NativeStringLocator, NativeStringSource};
use version_cursor::VersionCursor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NativePageRange {
    pub(crate) start: u32,
    pub(crate) count: u32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NativeHeader43Facts {
    pub(crate) catalog: NativePageRange,
    pub(crate) metadata: NativePageRange,
    pub(crate) database_id: [u8; 16],
    pub(crate) data_file_pages: u32,
    pub(crate) available_pages: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NativeUnknown {
    Source(ValidationIssue),
    UnsupportedLayout,
    Truncated,
    InvalidRange,
    Overflow,
    #[cfg(test)]
    SourceChanged,
    Cancelled,
    UnsupportedField {
        offset: u64,
        tag: u64,
    },
}
impl From<ValidationIssue> for NativeUnknown {
    fn from(value: ValidationIssue) -> Self {
        Self::Source(value)
    }
}

// Catalog-only checkpoint: no row/string-page decoding and no origin factory.
const PROFILE_TABLES: usize = 112;
const PROFILE_PROPERTIES: usize = 18;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NativeDefaultFacts {
    Null,
    Text(crate::storage::maintenance::inspection::validation::Span),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NativeCatalogEvent {
    BuiltinJsonType {
        id: u64,
        name: crate::storage::maintenance::inspection::validation::Span,
    },
    Set {
        number: u8,
        next_id: u64,
        count: u64,
    },
    Table {
        id: u64,
        name: crate::storage::maintenance::inspection::validation::Span,
        node: bool,
    },
    Property {
        table: u64,
        id: u32,
        name: crate::storage::maintenance::inspection::validation::Span,
        logical: u8,
        physical: u8,
        default: NativeDefaultFacts,
    },
    Column {
        table: u64,
        property: u32,
        column: u32,
    },
    RelationshipGroup {
        table: u64,
        source_multiplicity: u8,
        target_multiplicity: u8,
        direction: u8,
    },
    RelationshipEndpoint {
        table: u64,
        source: u64,
        target: u64,
        inner: u64,
        source_flag: bool,
        target_flag: bool,
    },
    Index {
        entry: u64,
        table: u64,
        name: crate::storage::maintenance::inspection::validation::Span,
        kind: crate::storage::maintenance::inspection::validation::Span,
        property: u32,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NativeCatalogTraceFacts {
    pub(crate) tables: u64,
    pub(crate) nodes: u64,
    pub(crate) indexes: u64,
    pub(crate) consumed_bytes: u64,
}
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NativePrimitiveMetadata {
    pub(crate) page: u32,
    pub(crate) pages: u32,
    pub(crate) values: u64,
    pub(crate) min: [u8; 16],
    pub(crate) max: [u8; 16],
    pub(crate) compression: u8,
}
const _: [(); 56] = [(); std::mem::size_of::<NativePrimitiveMetadata>()];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NativeSelectedTable {
    Repository,
    SourceRoot,
    File,
    Contains,
}
impl NativeSelectedTable {
    fn fields(self) -> [&'static [u8]; 5] {
        // Use projection slot order to map catalog columns. The last slot
        // always carries the metadata JSON string.
        match self {
            Self::Repository | Self::SourceRoot => [b"id", b"label", b"kind", b"path", b"metadata"],
            Self::File => [b"id", b"kind", b"path", b"content_hash", b"metadata"],
            Self::Contains => [b"id", b"kind", b"source_id", b"target_id", b"metadata"],
        }
    }
}
#[derive(Debug, Clone, Copy)]
pub(crate) struct NativeSelectedRow {
    pub(crate) table: NativeSelectedTable,
    pub(crate) ordinal: u64,
    /// SQL NULL is None; an empty string is Some(locator with length zero).
    pub(crate) fields: [Option<NativeStringLocator>; 5],
    /// Quoted JSON string span in the logical metadata field, if present.
    pub(crate) canonical_key: Option<crate::storage::maintenance::inspection::validation::Span>,
}
#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "native_projection/tests/selected_tests.rs"]
mod selected_tests;

#[cfg(test)]
#[path = "native_projection/tests/selected_oracle_tests.rs"]
mod selected_oracle_tests;

#[cfg(test)]
#[path = "native_projection/tests/dictionary_tests.rs"]
mod dictionary_tests;

#[cfg(test)]
pub(crate) mod index_tests;

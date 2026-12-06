//! Finite native format facts only. These do not certify a producer profile,
//! database origin, loader usability, source stability or retirement authority.
use super::maintenance_budget::CleanupMemory;
use super::maintenance_validation::{ByteSource, ValidationIssue};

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
mod strings;
mod version_cursor;
mod version_frames;

pub(crate) use catalog::trace_native_catalog43;
use columns::{check_selected_segment_ranges, ColumnCursor, StringSegment};
use cursor::CatalogCursor;
pub(crate) use header::scan_native_header43;
#[cfg(test)]
use header::HEADER_BYTES;
use logical_metadata::metadata_canonical_key;
use metadata::trace_native_metadata43;
#[cfg(test)]
use metadata::NativeMetadataEvent;
use page_cache::NativeDataScratch;
use page_range::{check_range, INVALID_PAGE, PAGE_BYTES};
use scalar::{scalar, unsigned_bounds};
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
    Text(super::maintenance_validation::Span),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NativeCatalogEvent {
    BuiltinJsonType {
        id: u64,
        name: super::maintenance_validation::Span,
    },
    Set {
        number: u8,
        next_id: u64,
        count: u64,
    },
    Table {
        id: u64,
        name: super::maintenance_validation::Span,
        node: bool,
    },
    Property {
        table: u64,
        id: u32,
        name: super::maintenance_validation::Span,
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
        name: super::maintenance_validation::Span,
        kind: super::maintenance_validation::Span,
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
    pub(crate) canonical_key: Option<super::maintenance_validation::Span>,
}
#[derive(Clone, Copy)]
struct SelectedMap {
    table: u64,
    kind: NativeSelectedTable,
    properties: [u32; 5],
    columns: [u32; 5],
}
/// Visit the four selected NODE tables. Framing and DATA facts are revoked by
/// any later error. `check` must enforce cancellation and source-incarnation
/// stability; it runs before/after every pass and before every emitted row.
/// Table/schema provenance and cache association remain separate consumers.
pub(crate) fn scan_native_selected43<S: ByteSource + ?Sized>(
    source: &S,
    memory: &CleanupMemory,
    check: &mut impl FnMut() -> Result<(), NativeUnknown>,
    emit: &mut impl FnMut(NativeSelectedRow) -> Result<(), NativeUnknown>,
) -> Result<u64, NativeUnknown> {
    use super::maintenance_validation::Span;
    check()?;
    let floor = std::mem::size_of::<[SelectedMap; 4]>()
        .checked_add(std::mem::size_of::<[Option<ColumnCursor<'_, S>>; 5]>())
        .and_then(|n| n.checked_add(std::mem::size_of::<CatalogCursor<'_, S>>()))
        .and_then(|n| n.checked_add(std::mem::size_of::<VersionCursor<'_, S>>()))
        .and_then(|n| n.checked_add(std::mem::size_of::<NativeDataScratch>()))
        .and_then(|n| n.checked_add(std::mem::size_of::<NativeSelectedRow>() * 2))
        .and_then(|n| n.checked_add(std::mem::size_of::<StringSegment>() * 2))
        .and_then(|n| n.checked_add(std::mem::size_of::<NativePrimitiveMetadata>() * 5))
        .and_then(|n| n.checked_add(std::mem::size_of::<[Span; 5]>() + 512))
        .ok_or(NativeUnknown::Overflow)?;
    let _floor = memory.reserve(floor).map_err(ValidationIssue::from)?;
    let mut maps = std::array::from_fn::<_, 4, _>(|i| SelectedMap {
        table: u64::MAX,
        kind: [
            NativeSelectedTable::Repository,
            NativeSelectedTable::SourceRoot,
            NativeSelectedTable::File,
            NativeSelectedTable::Contains,
        ][i],
        properties: [u32::MAX; 5],
        columns: [u32::MAX; 5],
    });
    let header = scan_native_header43(source, memory)?;
    let matcher = CatalogCursor::new(source, 0, source.len())?;
    trace_native_catalog43(source, memory, &mut |event| {
        match event {
            NativeCatalogEvent::Table {
                id,
                name,
                node: true,
            } => {
                for (i, n) in [
                    b"Repository".as_slice(),
                    b"SourceRoot",
                    b"File",
                    b"Contains",
                ]
                .iter()
                .enumerate()
                {
                    if matcher.matches(name, n)? {
                        if maps[i].table != u64::MAX {
                            return Err(NativeUnknown::UnsupportedLayout);
                        }
                        maps[i].table = id;
                    }
                }
            }
            NativeCatalogEvent::Property {
                table,
                id,
                name,
                logical,
                physical,
                ..
            } => {
                if let Some(m) = maps.iter_mut().find(|m| m.table == table) {
                    for (i, n) in m.kind.fields().iter().enumerate() {
                        if matcher.matches(name, n)? {
                            if (logical, physical) != if i == 4 { (60, 21) } else { (50, 20) }
                                || m.properties[i] != u32::MAX
                            {
                                return Err(NativeUnknown::UnsupportedLayout);
                            }
                            m.properties[i] = id;
                        }
                    }
                }
            }
            NativeCatalogEvent::Column {
                table,
                property,
                column,
            } => {
                if let Some(m) = maps.iter_mut().find(|m| m.table == table) {
                    for (i, p) in m.properties.iter().enumerate() {
                        if *p == property {
                            m.columns[i] = column;
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(())
    })?;
    if maps
        .iter()
        .any(|m| m.table == u64::MAX || m.columns.contains(&u32::MAX))
    {
        return Err(NativeUnknown::UnsupportedLayout);
    }
    // Complete framing validates duplicate/missing metadata tables and all
    // version trailers before any selected row callback can be accepted.
    trace_native_metadata43(source, memory, &mut |_| check())?;
    check()?;
    if header.catalog.start == 0
        || header.metadata.start == 0
        || header.data_file_pages == 0
        || u64::from(header.catalog.start) + u64::from(header.catalog.count)
            > u64::from(header.data_file_pages)
        || u64::from(header.metadata.start) + u64::from(header.metadata.count)
            > u64::from(header.data_file_pages)
    {
        return Err(NativeUnknown::InvalidRange);
    }
    let a = u64::from(header.catalog.start);
    let b = u64::from(header.metadata.start);
    if a < b + u64::from(header.metadata.count) && b < a + u64::from(header.catalog.count) {
        return Err(NativeUnknown::InvalidRange);
    }
    let start = u64::from(header.metadata.start) * PAGE_BYTES;
    let end = start + u64::from(header.metadata.count) * PAGE_BYTES;
    let mut reader = CatalogCursor::new(source, start, end)?;
    let tables = reader.u64()?;
    let mut emitted = 0u64;
    let scratch = std::cell::RefCell::new(NativeDataScratch::new());
    for _ in 0..tables {
        check()?;
        let table = reader.u64()?;
        let groups = reader.u64()?;
        let selected = maps.iter().find(|m| m.table == table).copied();
        for _ in 0..groups {
            check()?;
            reader.u64()?;
            reader.flag()?;
            if reader.byte()? != 0 {
                return Err(reader.fail(117));
            }
            if !reader.flag()? {
                continue;
            }
            let columns = reader.u64()?;
            let mut spans = [Span::default(); 5];
            let mut rows = 0;
            for column in 0..columns {
                let begin = reader.at;
                reader.flag()?;
                let segments = reader.u64()?;
                let mut total = 0u64;
                for _ in 0..segments {
                    let field = selected
                        .and_then(|m| m.columns.iter().position(|c| u64::from(*c) == column));
                    let values = if let Some(field) = field {
                        let segment = reader.string_segment(u64::from(header.data_file_pages))?;
                        let expected = if field == 4 { (60, 21) } else { (50, 20) };
                        if (segment.logical, segment.physical) != expected {
                            return Err(reader.fail(121));
                        }
                        check_selected_segment_ranges(segment, header)?;
                        segment.parent.values
                    } else {
                        reader.chunk_data(header.available_pages)?.2.values
                    };
                    total = total.checked_add(values).ok_or(NativeUnknown::Overflow)?;
                }
                rows = total;
                if let Some(m) = selected {
                    for (i, c) in m.columns.iter().enumerate() {
                        if u64::from(*c) == column {
                            spans[i] = Span {
                                start: begin,
                                end: reader.at,
                            };
                        }
                    }
                }
            }
            let row_start = reader.u64()?;
            let version_start = reader.at;
            reader.versions()?;
            let resume = reader.at;
            if let Some(m) = selected {
                if spans.iter().any(|s| s.start == s.end) {
                    return Err(reader.fail(118));
                }
                let mut cursors = std::array::from_fn::<_, 5, _>(|_| None);
                for i in 0..5 {
                    cursors[i] = Some(ColumnCursor::new(source, spans[i])?);
                }
                let mut versions = VersionCursor::new(source, version_start, resume)?;
                for row in 0..rows {
                    check()?;
                    let visible = versions.visible(row)?;
                    if !visible {
                        continue;
                    }
                    let mut fields = [None; 5];
                    if m.kind == NativeSelectedTable::Contains {
                        fields[1] = cursors[1].as_mut().unwrap().value(
                            row,
                            header,
                            &mut scratch.borrow_mut(),
                        )?;
                        let Some(kind) = fields[1] else {
                            return Err(reader.fail(119));
                        };
                        let logical = RowStringSource {
                            source,
                            locator: kind,
                            scratch: &scratch,
                        };
                        validate_logical_utf8(&logical, memory)?;
                        if !logical_matches(&logical, b"repository_source_root")?
                            && !logical_matches(&logical, b"source_root_file")?
                        {
                            continue;
                        }
                    }
                    for i in 0..5 {
                        if fields[i].is_none() {
                            fields[i] = cursors[i].as_mut().unwrap().value(
                                row,
                                header,
                                &mut scratch.borrow_mut(),
                            )?;
                        }
                    }
                    for locator in fields.iter().flatten() {
                        validate_logical_utf8(
                            &RowStringSource {
                                source,
                                locator: *locator,
                                scratch: &scratch,
                            },
                            memory,
                        )?;
                    }
                    let canonical_key = if let Some(locator) = fields[4] {
                        metadata_canonical_key(
                            &RowStringSource {
                                source,
                                locator,
                                scratch: &scratch,
                            },
                            memory,
                        )?
                    } else {
                        None
                    };
                    if canonical_key.is_none() {
                        return Err(reader.fail(120));
                    }
                    emit(NativeSelectedRow {
                        table: m.kind,
                        ordinal: row_start.checked_add(row).ok_or(NativeUnknown::Overflow)?,
                        fields,
                        canonical_key,
                    })?;
                    emitted = emitted.checked_add(1).ok_or(NativeUnknown::Overflow)?;
                }
            }
        }
        reader.u64()?;
        let stats = reader.u64()?;
        for _ in 0..stats {
            if reader.flag()? {
                reader.skip(64)?;
            }
        }
        let indexes = reader.u64()?;
        for _ in 0..indexes {
            reader.text(memory)?;
            reader.text(memory)?;
            reader.u64()?;
            let n = reader.u64()?;
            for _ in 0..n {
                reader.u32()?;
            }
            let n = reader.u64()?;
            reader.skip(n)?;
            reader.flag()?;
            reader.flag()?;
            let n = reader.u64()?;
            reader.skip(n)?;
        }
    }
    check()?;
    Ok(emitted)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "maintenance_native_projection/tests/selected_tests.rs"]
mod selected_tests;

#[cfg(test)]
#[path = "maintenance_native_projection/tests/selected_oracle_tests.rs"]
mod selected_oracle_tests;

#[cfg(test)]
#[path = "maintenance_native_projection/tests/dictionary_tests.rs"]
mod dictionary_tests;

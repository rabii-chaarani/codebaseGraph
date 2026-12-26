use super::{ByteSource, CleanupMemory, NativeUnknown, ValidationIssue};
use crate::storage::maintenance::collection::json::MaintenanceJsonReader;
use crate::storage::maintenance::inspection::validation::Span;
use std::cell::Cell;

mod input;
mod key;
mod scope;

pub(super) fn metadata_canonical_key(
    source: &impl ByteSource,
    memory: &CleanupMemory,
) -> Result<Option<Span>, NativeUnknown> {
    let source_error = Cell::new(None);
    let input = input::LogicalRead::new(source, &source_error);
    let mut reader = MaintenanceJsonReader::new(input, memory).map_err(ValidationIssue::from)?;
    let mut scan = key::KeyScan::default();
    while let Some(token) = reader.next_token().map_err(|error| {
        NativeUnknown::Source(
            source_error
                .take()
                .unwrap_or_else(|| ValidationIssue::from(error)),
        )
    })? {
        scan.observe(token, source, memory)?;
    }
    scan.finish()
}

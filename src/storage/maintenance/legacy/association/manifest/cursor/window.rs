use crate::storage::maintenance::collection::json::{MaintenanceJsonReader, TokenKind};
use crate::storage::maintenance::legacy::association::{CleanupMemory, LegacyIssue, Window};
use std::fs::File;

pub(super) fn object<'a>(
    file: &'a File,
    at: u64,
    end: u64,
    prefix: bool,
    memory: &CleanupMemory,
) -> Result<MaintenanceJsonReader<Window<'a>>, LegacyIssue> {
    let mut reader = MaintenanceJsonReader::new(
        Window {
            source: crate::storage::maintenance::legacy::association::WindowSource::File(file),
            at,
            end,
            prefix,
        },
        memory,
    )?;
    if reader.next_token()?.map(|token| token.kind) != Some(TokenKind::ObjectStart) {
        return Err(LegacyIssue::Unknown);
    }
    Ok(reader)
}

use super::{CleanupMemory, Parser, ReferenceIssue, Source};
use {
    crate::storage::maintenance::collection::json::MaintenanceJsonReader,
    crate::storage::maintenance::collection::references::parser::input::source::Input,
};

pub(super) fn initialize<'a>(
    source: &'a Source<'a>,
    key: [u8; 32],
    memory: &'a CleanupMemory,
    cancel: &'a dyn Fn() -> bool,
) -> Result<Parser<'a>, ReferenceIssue> {
    let reader = MaintenanceJsonReader::new(
        Input {
            source,
            offset: 0,
            end: source.len,
        },
        memory,
    )?;
    Ok(Parser {
        source,
        reader,
        memory,
        cancel,
        key: key_literal(key),
        context: None,
    })
}

fn key_literal(key: [u8; 32]) -> [u8; 66] {
    let mut literal = [b'"'; 66];
    let hex = b"0123456789abcdef";
    for (i, b) in key.iter().enumerate() {
        literal[1 + 2 * i] = hex[(b >> 4) as usize];
        literal[2 + 2 * i] = hex[(b & 15) as usize];
    }
    literal
}

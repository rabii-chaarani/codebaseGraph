use crate::storage::maintenance::inspection::validation::{
    CleanupMemory, NumberFacts, NumberKind, ValidationIssue,
};
use std::io::Cursor;

mod oracle;
mod syntax;

/// Check the parsed value and the spelling produced by the pinned serializer.
pub(crate) fn number_facts(
    bytes: &[u8],
    kind: NumberKind,
    memory: &CleanupMemory,
) -> Result<NumberFacts, ValidationIssue> {
    // Account for the fixed token/output buffers and bounded parser error storage.
    let _workspace = memory.reserve(1024)?;
    if bytes.len() > 64 || !syntax::valid(bytes) {
        return Ok(NumberFacts {
            typed: false,
            stable: false,
        });
    }
    let mut output = [0; 64];
    let mut cursor = Cursor::new(&mut output[..]);
    let typed = oracle::write(bytes, kind, &mut cursor).is_some();
    let len = cursor.position() as usize;
    Ok(NumberFacts {
        typed,
        stable: typed && output.get(..len) == Some(bytes),
    })
}

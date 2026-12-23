use crate::storage::maintenance::legacy::association::cache::decoded;
use crate::storage::maintenance::legacy::association::{
    validation, CleanupMemory, File, FileSource, FixedFileStamp, LegacyIssue, ValidationIssue,
};

use crate::storage::maintenance::inspection::validation::ArtifactFacts;

pub(super) fn prove(
    file: &File,
    stamp: FixedFileStamp,
    key: [u8; 32],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<(ArtifactFacts, Option<u64>), LegacyIssue> {
    let source = FileSource {
        file,
        len: stamp.len(),
    };
    let logical = decoded::Spool::open(&source, memory, cancel)?;
    decoded::scan(&source, &logical, |source| {
        let facts = validation::scan_artifact(source, memory, &mut |_| {
            if cancel() {
                Err(ValidationIssue::Cancelled)
            } else {
                Ok(())
            }
        })?;
        if facts.key != key
            || !facts.producer_tokens
            || !validation::wire_checksum_matches(source, &facts, memory)?
        {
            return Err(LegacyIssue::Unknown);
        }
        validation::join_raw_rows(&validation::ArtifactEvents { source }, memory, 256)?;
        Ok((facts, logical.as_ref().map(|_| source.len())))
    })
}

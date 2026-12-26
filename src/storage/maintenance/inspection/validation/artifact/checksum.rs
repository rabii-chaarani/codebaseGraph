use crate::storage::maintenance::inspection::validation::{
    ArtifactFacts, ByteSource, CleanupMemory, MaintenanceJsonReader, SpanReader, ValidationIssue,
};

/// Whitespace-compacted wire checksum fact. Typed loader equivalence also needs
/// stable scalar forms, complete schema/defaults, the actual loader Map order,
/// and raw-row equality. Cargo.lock's indexmap alone does not establish that
/// the root runtime (rather than a build dependency) enables preserve_order.
pub(crate) fn wire_checksum_matches<S: ByteSource + ?Sized>(
    source: &S,
    facts: &ArtifactFacts,
    memory: &CleanupMemory,
) -> Result<bool, ValidationIssue> {
    let reader = MaintenanceJsonReader::new(SpanReader::new(source, facts.partition)?, memory)?;
    Ok(reader.finish()?.1 == facts.payload_digest)
}

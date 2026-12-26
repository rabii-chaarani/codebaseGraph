use super::Scanner;
use crate::storage::maintenance::inspection::validation::{
    partition_id_matches, ArtifactFacts, ByteSource, ValidationIssue,
};

pub(super) fn require<S: ByteSource + ?Sized>(
    mut scanner: Scanner<'_, S>,
) -> Result<ArtifactFacts, ValidationIssue> {
    if scanner.reader.next_token()?.is_some() {
        return Err(ValidationIssue::Schema);
    }
    let facts = scanner.facts;
    if facts.declared_nodes != facts.actual_nodes || facts.declared_edges != facts.actual_edges {
        return Err(ValidationIssue::RawRowsDiffer);
    }
    if !partition_id_matches(scanner.source, facts.path, facts.partition_id)? {
        return Err(ValidationIssue::RawRowsDiffer);
    }
    usize::try_from(facts.declared_nodes).map_err(|_| ValidationIssue::Numeric)?;
    usize::try_from(facts.declared_edges).map_err(|_| ValidationIssue::Numeric)?;
    Ok(facts)
}

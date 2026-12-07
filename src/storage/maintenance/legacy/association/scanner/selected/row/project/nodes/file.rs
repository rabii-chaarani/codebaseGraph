use super::{compare, required, Facts, Identity, LegacyIssue, Span};

pub(super) fn project(facts: &Facts<'_>, id: Identity) -> Result<[Span; 5], LegacyIssue> {
    compare::literal(facts, id.kind, b"file")?;
    let path = required(&facts.fields, 4)?;
    compare::same(facts, path, facts.scope.record.path)?;
    compare::same(facts, id.canonical, facts.scope.record.path)?;
    Ok([id.id, id.kind, path, facts.scope.record.hash, id.canonical])
}

use super::{compare, required, Facts, Identity, LegacyIssue, Span};

pub(super) fn project(facts: &Facts<'_>, id: Identity) -> Result<[Span; 5], LegacyIssue> {
    compare::literal(facts, id.kind, b"repository")?;
    let path = required(&facts.fields, 4)?;
    compare::literal(facts, path, b"")?;
    compare::literal(facts, id.canonical, facts.scope.binding.label)?;
    let label = required(&facts.fields, 2)?;
    compare::same(facts, label, id.canonical)?;
    Ok([id.id, label, id.kind, path, id.canonical])
}

use super::{compare, required, Facts, Identity, LegacyIssue, Span};

pub(super) fn project(facts: &Facts<'_>, id: Identity) -> Result<[Span; 5], LegacyIssue> {
    compare::literal(facts, id.kind, b"sourceroot")?;
    compare::literal(facts, id.canonical, facts.scope.binding.repository)?;
    let label = required(&facts.fields, 2)?;
    compare::same(facts, label, id.canonical)?;
    let path = required(&facts.fields, 4)?;
    compare::same(facts, path, id.canonical)?;
    Ok([id.id, label, id.kind, path, id.canonical])
}

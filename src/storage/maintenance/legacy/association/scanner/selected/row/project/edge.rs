use super::super::fields::required;
use super::{compare, Facts, Identity, LegacyIssue, Span};

mod identifiers;
mod key;
mod role;

pub(super) fn project(facts: &Facts<'_>, id: Identity) -> Result<Option<[Span; 5]>, LegacyIssue> {
    if !facts.scope.edge {
        return Err(LegacyIssue::Unknown);
    }
    let Some(role) = role::read(facts, id.kind)? else {
        return Ok(None);
    };
    let ids = identifiers::read(facts)?;
    let (source_id, target_id) = role::endpoints(role, &ids);
    let from = required(&facts.fields, 5)?;
    compare::literal(facts, from, source_id)?;
    let to = required(&facts.fields, 6)?;
    compare::literal(facts, to, target_id)?;
    let (key, len) = key::encode(source_id, target_id, role::name(role))?;
    compare::literal(facts, id.canonical, &key[..len])?;
    Ok(Some([id.id, id.kind, from, to, id.canonical]))
}

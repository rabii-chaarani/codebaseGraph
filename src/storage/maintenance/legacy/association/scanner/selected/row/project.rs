use super::classification::domain::Domain;
use super::classification::identity::Identity;
use super::context::Facts;
use crate::storage::maintenance::inspection::validation::Span;
use crate::storage::maintenance::legacy::association::LegacyIssue;

mod compare;
mod edge;
mod nodes;

pub(super) fn fields(
    facts: &Facts<'_>,
    domain: Domain,
    identity: Identity,
) -> Result<Option<[Span; 5]>, LegacyIssue> {
    if matches!(domain, Domain::Contains) {
        return edge::project(facts, identity);
    }
    if facts.scope.edge {
        return Err(LegacyIssue::Unknown);
    }
    nodes::project(facts, domain, identity).map(Some)
}

use super::super::fields::required;
use super::{compare, Domain, Facts, Identity, LegacyIssue, Span};

mod file;
mod repository;
mod source_root;

pub(super) fn project(
    facts: &Facts<'_>,
    domain: Domain,
    identity: Identity,
) -> Result<[Span; 5], LegacyIssue> {
    match domain {
        Domain::Repository => repository::project(facts, identity),
        Domain::SourceRoot => source_root::project(facts, identity),
        Domain::File => file::project(facts, identity),
        Domain::Contains => unreachable!("relationship rows use endpoint validation"),
    }
}

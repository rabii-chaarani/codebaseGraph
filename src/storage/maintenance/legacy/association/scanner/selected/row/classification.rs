use super::{context::Facts, LegacyIssue};
use domain::Domain;
use identity::Identity;

pub(super) mod domain;
pub(super) mod identity;

pub(super) fn read(facts: &Facts<'_>) -> Result<Option<(Domain, Identity)>, LegacyIssue> {
    let Some(domain) = domain::classify(facts)? else {
        return Ok(None);
    };
    Ok(Some((domain, identity::verify(facts, domain)?)))
}

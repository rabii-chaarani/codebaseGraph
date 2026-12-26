use super::super::context::Facts;
use super::super::fields;
use crate::storage::maintenance::legacy::association::{json_literal, LegacyIssue};

#[derive(Clone, Copy)]
#[repr(u64)]
pub(in super::super) enum Domain {
    Repository = 1,
    SourceRoot = 2,
    File = 3,
    Contains = 4,
}

mod key;

pub(in super::super) use key::prefix;

const NODE_KINDS: [(Domain, &[u8]); 3] = [
    (Domain::Repository, b"Repository"),
    (Domain::SourceRoot, b"SourceRoot"),
    (Domain::File, b"File"),
];

pub(super) fn classify(facts: &Facts<'_>) -> Result<Option<Domain>, LegacyIssue> {
    let table = fields::required(&facts.fields, 1)?;
    for (domain, name) in NODE_KINDS {
        if json_literal(facts.bytes, table, name, facts.memory)? {
            return Ok(Some(domain));
        }
    }
    if facts.scope.edge && json_literal(facts.bytes, table, b"Contains", facts.memory)? {
        return Ok(Some(Domain::Contains));
    }
    Ok(None)
}

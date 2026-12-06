use super::super::context::Facts;
use super::super::fields;
use super::domain::{prefix, Domain};
use crate::storage::maintenance::inspection::validation::{KeyEncoding, Span};
use crate::storage::maintenance::legacy::association::{id_bytes, json_literal, LegacyIssue};

pub(in super::super) struct Identity {
    pub(in super::super) id: Span,
    pub(in super::super) kind: Span,
    pub(in super::super) canonical: Span,
}

pub(super) fn verify(facts: &Facts<'_>, domain: Domain) -> Result<Identity, LegacyIssue> {
    let id = fields::required(&facts.fields, 0)?;
    let kind = fields::required(&facts.fields, 3)?;
    let canonical = fields::required(&facts.fields, 7)?;
    let (expected, length) = id_bytes(
        facts.bytes,
        canonical,
        KeyEncoding::JsonDecoded,
        prefix(domain),
        facts.memory,
    )?;
    if !json_literal(facts.bytes, id, &expected[..length], facts.memory)? {
        return Err(LegacyIssue::Unknown);
    }
    Ok(Identity {
        id,
        kind,
        canonical,
    })
}

mod context;
mod read;

use super::{JsonToken, Parser, ReferenceIssue, TokenKind};
use crate::storage::maintenance::inspection::validation::Span;

const FIELDS: &[&[u8]] = &[
    br#""path""#,
    br#""content_hash""#,
    br#""language""#,
    br#""partition_id""#,
    br#""artifact_key""#,
    br#""node_ids""#,
    br#""edge_ids""#,
    br#""node_types""#,
    br#""edge_types""#,
    br#""node_count""#,
    br#""edge_count""#,
    br#""materialized_at""#,
];

impl Parser<'_> {
    pub(super) fn entry(&mut self, token: JsonToken) -> Result<(), ReferenceIssue> {
        if token.kind != TokenKind::ObjectStart {
            return Err(ReferenceIssue::Unknown);
        }
        if let Some(context) = self.entry_context()? {
            self.record_context(context)?;
        }
        Ok(())
    }
}

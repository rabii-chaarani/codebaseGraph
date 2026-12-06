use super::{JsonToken, Parser, ReferenceIssue, TokenKind};
use crate::storage::maintenance::collection::references::parser::input::source::Input;

impl Parser<'_> {
    pub(in crate::storage::maintenance::collection::references::parser) fn unsigned(
        &self,
        token: JsonToken,
    ) -> Result<(), ReferenceIssue> {
        if !matches!(token.kind, TokenKind::Number) {
            return Err(ReferenceIssue::Unknown);
        }
        self.parse_number(token)?
            .as_u64()
            .map(|_| ())
            .ok_or(ReferenceIssue::Unknown)
    }

    pub(super) fn parse_number(
        &self,
        token: JsonToken,
    ) -> Result<serde_json::Number, ReferenceIssue> {
        if serde_json::from_str::<serde_json::Number>("1e9999").is_ok() {
            return Err(ReferenceIssue::Unknown);
        }
        serde_json::from_reader(Input {
            source: self.source,
            offset: token.start,
            end: token.end,
        })
        .map_err(|_| ReferenceIssue::Unknown)
    }
}

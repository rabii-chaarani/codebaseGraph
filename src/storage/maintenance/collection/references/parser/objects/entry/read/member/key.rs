use super::{Parser, ReferenceIssue};
use {
    crate::storage::maintenance::collection::json::JsonToken,
    crate::storage::maintenance::collection::json::TokenKind,
};

impl Parser<'_> {
    pub(super) fn matches_key(&self, token: JsonToken) -> Result<bool, ReferenceIssue> {
        if token.kind == TokenKind::Null {
            return Ok(false);
        }
        self.string(token)?;
        self.equal(token, &self.key)
    }
}

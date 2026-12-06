mod number;
mod skip;

use super::{JsonToken, Parser, ReferenceIssue, TokenKind};

impl Parser<'_> {
    pub(in crate::storage::maintenance::collection::references::parser) fn token(
        &mut self,
    ) -> Result<JsonToken, ReferenceIssue> {
        if (self.cancel)() {
            return Err(ReferenceIssue::Cancelled);
        }
        let token = self.reader.next_token()?.ok_or(ReferenceIssue::Unknown)?;
        if matches!(token.kind, TokenKind::Number) {
            self.parse_number(token)?;
        }
        Ok(token)
    }
}

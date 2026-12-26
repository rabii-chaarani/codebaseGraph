use crate::storage::maintenance::collection::json::{JsonToken, TokenKind};
use crate::storage::maintenance::inspection::validation::Span;
use crate::storage::maintenance::legacy::association::{LegacyIssue, Scanner};

mod canonical;

impl Scanner<'_> {
    pub(in crate::storage::maintenance::legacy::association) fn metadata_key(
        &mut self,
        token: JsonToken,
    ) -> Result<Span, LegacyIssue> {
        if token.kind != TokenKind::ObjectStart {
            return Err(LegacyIssue::Unknown);
        }
        let mut canonical = None;
        loop {
            let key = self.token()?;
            if key.kind == TokenKind::ObjectEnd {
                return canonical.ok_or(LegacyIssue::Unknown);
            }
            canonical::inspect(self, key, &mut canonical)?;
        }
    }
}

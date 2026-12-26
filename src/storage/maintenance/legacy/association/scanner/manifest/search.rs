use crate::storage::maintenance::collection::json::{JsonToken, TokenKind};
use crate::storage::maintenance::legacy::association::{LegacyIssue, Scanner};

mod values;

impl Scanner<'_> {
    pub(in crate::storage::maintenance::legacy::association) fn search_backend(
        &mut self,
        token: JsonToken,
    ) -> Result<(), LegacyIssue> {
        if token.kind == TokenKind::Null {
            return Ok(());
        }
        if token.kind != TokenKind::ObjectStart {
            return Err(LegacyIssue::Unknown);
        }
        let mut seen = 0u8;
        loop {
            let key = self.token()?;
            if key.kind == TokenKind::ObjectEnd {
                break;
            }
            values::read(self, key, &mut seen)?;
        }
        if seen & 3 != 3 {
            return Err(LegacyIssue::Unknown);
        }
        Ok(())
    }
}

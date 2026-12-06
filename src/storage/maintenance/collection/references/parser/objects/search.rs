mod member;

use super::{JsonToken, Parser, ReferenceIssue, TokenKind};

const FIELDS: &[&[u8]] = &[
    br#""backend""#,
    br#""format_version""#,
    br#""files""#,
    br#""document_count""#,
    br#""term_count""#,
    br#""total_tokens""#,
];

impl Parser<'_> {
    pub(super) fn search(&mut self, token: JsonToken) -> Result<(), ReferenceIssue> {
        if token.kind == TokenKind::Null {
            return Ok(());
        }
        if token.kind != TokenKind::ObjectStart {
            return Err(ReferenceIssue::Unknown);
        }
        let mut seen = 0u16;
        while let Some(field) = self.next_field(FIELDS, &mut seen)? {
            self.search_member(field)?;
        }
        if seen & 3 != 3 {
            return Err(ReferenceIssue::Unknown);
        }
        Ok(())
    }
}

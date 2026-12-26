use crate::storage::maintenance::collection::json::{JsonToken, TokenKind};
use crate::storage::maintenance::legacy::association::{LegacyIssue, Scanner};

mod map;

impl Scanner<'_> {
    pub(in crate::storage::maintenance::legacy::association) fn strings(
        &mut self,
        token: JsonToken,
        is_map: bool,
    ) -> Result<u64, LegacyIssue> {
        let (begin, end) = if is_map {
            (TokenKind::ObjectStart, TokenKind::ObjectEnd)
        } else {
            (TokenKind::ArrayStart, TokenKind::ArrayEnd)
        };
        if token.kind != begin {
            return Err(LegacyIssue::Unknown);
        }
        let mut previous = None;
        let mut count = 0u64;
        loop {
            let next = self.token()?;
            if next.kind == end {
                return Ok(count);
            }
            if is_map {
                map::read(self, next, &mut previous)?;
            } else {
                self.string(next)?;
            }
            count = count.checked_add(1).ok_or(LegacyIssue::Unknown)?;
        }
    }
}

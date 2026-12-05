mod array;
mod map;

use super::{JsonToken, Parser, ReferenceIssue, TokenKind};

impl Parser<'_> {
    pub(super) fn strings(&mut self, token: JsonToken, map: bool) -> Result<(), ReferenceIssue> {
        match (map, token.kind) {
            (true, TokenKind::ObjectStart) => self.string_map(),
            (false, TokenKind::ArrayStart) => self.string_array(),
            _ => Err(ReferenceIssue::Unknown),
        }
    }
}

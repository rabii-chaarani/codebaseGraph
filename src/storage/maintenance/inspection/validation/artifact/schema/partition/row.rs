use super::Scanner;
use crate::storage::maintenance::inspection::validation::{ByteSource, TokenKind, ValidationIssue};

mod edge;
mod node;
mod project;

impl<S: ByteSource + ?Sized> Scanner<'_, S> {
    pub(in crate::storage::maintenance::inspection::validation::artifact) fn rows(
        &mut self,
        edge: bool,
    ) -> Result<u64, ValidationIssue> {
        self.expect(TokenKind::ArrayStart)?;
        let mut count = 0u64;
        while self.peek()?.kind != TokenKind::ArrayEnd {
            if edge {
                project::read(self, edge::FIELDS, edge::OPTIONAL, 1, count, edge::field)?;
            } else {
                project::read(self, node::FIELDS, node::OPTIONAL, 0, count, node::field)?;
            }
            count = count.checked_add(1).ok_or(ValidationIssue::Overflow)?;
        }
        self.token()?;
        Ok(count)
    }
}

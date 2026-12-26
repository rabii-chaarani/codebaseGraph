use super::Scanner;
use crate::storage::maintenance::inspection::validation::{ByteSource, TokenKind, ValidationIssue};

mod names;
mod order;

impl<S: ByteSource + ?Sized> Scanner<'_, S> {
    pub(in crate::storage::maintenance::inspection::validation::artifact) fn object(
        &mut self,
        names: &[&str],
        required: u64,
        mut field: impl FnMut(&mut Self, usize) -> Result<(), ValidationIssue>,
    ) -> Result<(), ValidationIssue> {
        self.expect(TokenKind::ObjectStart)?;
        let mut order = order::Seen::default();
        while self.peek()?.kind != TokenKind::ObjectEnd {
            let key = self.key()?;
            let index = names::index(self.source, key, names)?;
            self.facts.producer_tokens &= order.observe(index)?;
            field(self, index)?;
        }
        self.token()?;
        order.require(required)
    }
}

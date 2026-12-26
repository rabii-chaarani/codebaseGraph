use super::{ByteSource, Scanner, TokenKind, ValidationIssue};

impl<S: ByteSource + ?Sized> Scanner<'_, S> {
    pub(in crate::storage::maintenance::inspection::validation::artifact) fn optional_string(
        &mut self,
    ) -> Result<(), ValidationIssue> {
        if self.peek()?.kind == TokenKind::Null {
            self.token()?;
            self.facts.producer_tokens = false;
        } else {
            self.string()?;
        }
        Ok(())
    }
}

use super::{raw, ByteSource, JsonToken, NumberKind, Scanner, Span, ValidationIssue};
use crate::storage::maintenance::inspection::validation::number_facts;

impl<S: ByteSource + ?Sized> Scanner<'_, S> {
    pub(in crate::storage::maintenance::inspection::validation::artifact) fn read_number_bytes(
        &mut self,
        token: JsonToken,
        kind: NumberKind,
        bytes: &mut [u8; 64],
    ) -> Result<usize, ValidationIssue> {
        let span = Span {
            start: token.start,
            end: token.end,
        };
        let len = raw::read(self.source, span, bytes)?;
        let facts = number_facts(&bytes[..len], kind, self.memory)?;
        self.facts.typed_numbers &= facts.typed;
        self.facts.stable_numbers &= facts.stable;
        Ok(len)
    }
}

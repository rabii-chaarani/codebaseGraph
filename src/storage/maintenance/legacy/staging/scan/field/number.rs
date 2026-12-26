use super::super::super::{validation, ByteSource, StagingIssue};
use super::super::Scanner;
use crate::storage::maintenance::collection::json::{JsonToken, TokenKind};
use crate::storage::maintenance::inspection::validation::NumberKind;

impl Scanner<'_> {
    pub(in crate::storage::maintenance::legacy::staging::scan) fn number(
        &self,
        t: JsonToken,
        kind: NumberKind,
    ) -> Result<(), StagingIssue> {
        if t.kind != TokenKind::Number || t.end < t.start || t.end - t.start > 64 {
            return Err(StagingIssue::Unknown);
        }
        let mut bytes = [0; 64];
        let n = (t.end - t.start) as usize;
        if self.source.read_at(t.start, &mut bytes[..n])? != n {
            return Err(StagingIssue::Changed);
        }
        let facts = validation::number_facts(&bytes[..n], kind, self.memory)?;
        if facts.typed && facts.stable {
            Ok(())
        } else {
            Err(StagingIssue::Unknown)
        }
    }
}

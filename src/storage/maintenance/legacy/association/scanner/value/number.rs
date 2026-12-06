use crate::storage::maintenance::collection::json::JsonToken;
use crate::storage::maintenance::collection::json::TokenKind;
use crate::storage::maintenance::legacy::association::LegacyIssue;
use crate::storage::maintenance::legacy::association::Scanner;

impl<'a> Scanner<'a> {
    pub(in crate::storage::maintenance::legacy::association) fn uint(
        &self,
        t: JsonToken,
    ) -> Result<u64, LegacyIssue> {
        if !matches!(t.kind, TokenKind::Number) {
            return Err(LegacyIssue::Unknown);
        }
        let mut raw = [0; 32];
        let len = t.end.checked_sub(t.start).ok_or(LegacyIssue::Unknown)? as usize;
        if len > raw.len() {
            return Err(LegacyIssue::Unknown);
        }
        let n = self.source.read_at(t.start, &mut raw[..len])?;
        if n != len {
            return Err(LegacyIssue::Unknown);
        }
        serde_json::from_slice::<u64>(&raw[..len]).map_err(|_| LegacyIssue::Unknown)
    }
}

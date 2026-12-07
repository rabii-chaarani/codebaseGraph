use super::row;
use crate::storage::maintenance::collection::json::{JsonToken, TokenKind};
use crate::storage::maintenance::legacy::association::cache::projection::{Binding, Rows};
use crate::storage::maintenance::legacy::association::{LegacyIssue, ManifestRecord, Scanner};

impl Scanner<'_> {
    pub(in crate::storage::maintenance::legacy::association) fn selected_array(
        &mut self,
        token: JsonToken,
        edge: bool,
        record: ManifestRecord,
        binding: &Binding<'_>,
        rows: &mut Rows<'_>,
    ) -> Result<(), LegacyIssue> {
        if token.kind != TokenKind::ArrayStart {
            return Err(LegacyIssue::Unknown);
        }
        let scope = row::Scope {
            binding,
            edge,
            record,
        };
        loop {
            let token = self.token()?;
            if token.kind == TokenKind::ArrayEnd {
                return Ok(());
            }
            row::project(self, token, &scope, rows)?;
            *rows.ordinal = rows.ordinal.checked_add(1).ok_or(LegacyIssue::Unknown)?;
        }
    }
}

mod files;
mod member;

use super::{Parser, ReferenceIssue, TokenKind};

const FIELDS: &[&[u8]] = &[
    br#""schema_version""#,
    br#""ontology""#,
    br#""parser_version""#,
    br#""graph_build_digest""#,
    br#""search_backend""#,
    br#""files""#,
];

impl Parser<'_> {
    pub(in crate::storage::maintenance::collection::references::parser) fn manifest(
        &mut self,
    ) -> Result<(), ReferenceIssue> {
        if self.token()?.kind != TokenKind::ObjectStart {
            return Err(ReferenceIssue::Unknown);
        }
        let mut seen = 0u16;
        while let Some(field) = self.next_field(FIELDS, &mut seen)? {
            self.manifest_member(field)?;
        }
        if seen & 7 != 7 || self.reader.next_token()?.is_some() {
            return Err(ReferenceIssue::Unknown);
        }
        Ok(())
    }
}

use super::super::super::{validation, KeyEncoding, Span, StagingIssue};
use super::super::Scanner;
use crate::storage::maintenance::collection::json::{JsonToken, TokenKind};

impl Scanner<'_> {
    pub(in crate::storage::maintenance::legacy::staging::scan) fn key<const N: usize>(
        &self,
        span: Span,
        key: &mut [u8; N],
    ) -> Result<usize, StagingIssue> {
        validation::copy_decoded_key(
            self.source,
            span,
            KeyEncoding::JsonDecoded,
            key,
            self.memory,
        )
        .map_err(Into::into)
    }

    pub(in crate::storage::maintenance::legacy::staging::scan) fn field_name(
        &self,
        token: JsonToken,
        key: &mut [u8; 32],
    ) -> Result<usize, StagingIssue> {
        if !matches!(token.kind, TokenKind::String { key: true, .. }) {
            return Err(StagingIssue::Unknown);
        }
        self.key(
            Span {
                start: token.start,
                end: token.end,
            },
            key,
        )
    }

    pub(in crate::storage::maintenance::legacy::staging::scan) fn literal(
        &self,
        span: Span,
        expected: &[u8],
    ) -> Result<bool, StagingIssue> {
        Ok(validation::compare_native_json(
            expected,
            Span {
                start: 0,
                end: expected.len() as u64,
            },
            self.source,
            span,
            self.memory,
        )? == std::cmp::Ordering::Equal)
    }
}

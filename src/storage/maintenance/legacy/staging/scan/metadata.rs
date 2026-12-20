mod observe;
mod shape;

use super::super::{Span, StagingIssue};
use super::Scanner;
use crate::storage::maintenance::collection::json;

impl Scanner<'_> {
    pub(in crate::storage::maintenance::legacy::staging::scan) fn metadata(
        &mut self,
        first: json::JsonToken,
    ) -> Result<Span, StagingIssue> {
        if first.kind != json::TokenKind::ObjectStart {
            return Err(StagingIssue::Unknown);
        }
        let mut shape = shape::Shape::new();
        while shape.depth > 0 {
            let token = self.token()?;
            shape.observe(self, token)?;
        }
        shape.canonical.ok_or(StagingIssue::Unknown)
    }
}

mod entry;
mod row;

use super::Scanner;
use crate::storage::maintenance::inspection::validation::{ByteSource, Span, ValidationIssue};

impl<S: ByteSource + ?Sized> Scanner<'_, S> {
    pub(in crate::storage::maintenance::inspection::validation::artifact) fn partition(
        &mut self,
    ) -> Result<(), ValidationIssue> {
        let start = self.peek()?.start;
        self.object(&["entry", "nodes", "edges"], 7, |s, i| {
            match i {
                0 => s.entry()?,
                1 => s.facts.actual_nodes = s.rows(false)?,
                2 => s.facts.actual_edges = s.rows(true)?,
                _ => unreachable!(),
            }
            Ok(())
        })?;
        let end = self.reader.position();
        self.facts.partition = Span { start, end };
        Ok(())
    }
}

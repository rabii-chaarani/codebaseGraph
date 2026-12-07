use crate::storage::maintenance::inspection::validation::ValidationIssue;

use super::Prefix;

pub(in super::super) enum Visit {
    Split,
    Complete,
}

pub(in super::super) fn visit(
    mut replay: impl FnMut(&Prefix) -> Result<Visit, ValidationIssue>,
) -> Result<(), ValidationIssue> {
    let mut prefix = Prefix::default();
    loop {
        match replay(&prefix)? {
            Visit::Split => prefix.extend(),
            Visit::Complete if !prefix.sibling() => return Ok(()),
            Visit::Complete => {}
        }
    }
}

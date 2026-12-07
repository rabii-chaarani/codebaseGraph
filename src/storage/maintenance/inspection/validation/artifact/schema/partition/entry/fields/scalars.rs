use super::super::super::Scanner;
use crate::storage::maintenance::inspection::validation::{
    ByteSource, NumberKind, ValidationIssue,
};

mod identity;
mod number;

pub(super) fn scan<S: ByteSource + ?Sized>(
    scanner: &mut Scanner<'_, S>,
    index: usize,
) -> Result<(), ValidationIssue> {
    match index {
        0 | 3 | 4 => return identity::scan(scanner, index),
        1 | 2 | 11 => {
            scanner.string()?;
        }
        9 => scanner.facts.declared_nodes = number::count(scanner)?,
        10 => scanner.facts.declared_edges = number::count(scanner)?,
        _ => unreachable!(),
    }
    Ok(())
}

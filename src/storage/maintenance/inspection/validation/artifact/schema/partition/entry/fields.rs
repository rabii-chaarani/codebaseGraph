use super::super::Scanner;
use crate::storage::maintenance::inspection::validation::{ByteSource, ValidationIssue};

mod scalars;

pub(super) fn scan<S: ByteSource + ?Sized>(
    scanner: &mut Scanner<'_, S>,
    index: usize,
) -> Result<(), ValidationIssue> {
    match index {
        5 => scanner.ids(0),
        6 => scanner.ids(1),
        7 => scanner.types(0),
        8 => scanner.types(1),
        _ => scalars::scan(scanner, index),
    }
}

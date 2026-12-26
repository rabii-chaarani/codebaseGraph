use super::super::Scanner;
use super::declared::{self, Declaration};
use crate::storage::maintenance::inspection::validation::{ByteSource, ValidationIssue};

mod scalars;

pub(super) fn scan<S: ByteSource + ?Sized>(
    scanner: &mut Scanner<'_, S>,
    index: usize,
) -> Result<(), ValidationIssue> {
    match index {
        5 => declared::scan(scanner, 0, Declaration::Id),
        6 => declared::scan(scanner, 1, Declaration::Id),
        7 => declared::scan(scanner, 0, Declaration::Type),
        8 => declared::scan(scanner, 1, Declaration::Type),
        _ => scalars::scan(scanner, index),
    }
}

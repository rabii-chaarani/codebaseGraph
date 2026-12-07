use super::{fields::Fields, scan};
use crate::storage::maintenance::legacy::association::{
    CleanupMemory, FileSource, LegacyIssue, Scanner, Span,
};
use std::fs::File;

pub(super) fn read(
    file: &File,
    len: u64,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Fields, LegacyIssue> {
    let source = FileSource { file, len };
    let mut scanner = Scanner::new(file, &source, Span { start: 0, end: len }, memory, cancel)?;
    scan::root(&mut scanner)
}

use super::decoded;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::association::{LegacyIssue, Scanner, Span};

mod binding;
mod object;

pub(in crate::storage::maintenance::legacy::association) use binding::{Binding, Rows};

pub(in crate::storage::maintenance::legacy::association) fn project_cache(
    binding: &Binding<'_>,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    mut rows: Rows<'_>,
) -> Result<[u8; 32], LegacyIssue> {
    let source = binding.physical();
    let logical = decoded::Spool::open(&source, memory, cancel)?;
    decoded::scan(&source, &logical, |source| {
        let mut scanner = Scanner::new(
            source,
            Span {
                start: 0,
                end: source.len(),
            },
            memory,
            cancel,
        )?;
        object::read(&mut scanner, binding, &mut rows)?;
        let digest = scanner.reader.finish()?.0;
        binding.physical_digest(digest, logical.is_some(), cancel)
    })
}

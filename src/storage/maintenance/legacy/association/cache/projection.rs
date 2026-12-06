use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::association::{
    fixed, FileSource, LegacyIssue, Scanner, Span,
};

mod binding;
mod object;

pub(in crate::storage::maintenance::legacy::association) use binding::{Binding, Rows};

pub(in crate::storage::maintenance::legacy::association) fn project_cache(
    binding: &Binding<'_>,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    mut rows: Rows<'_>,
) -> Result<[u8; 32], LegacyIssue> {
    let length = binding.stamp.len();
    let source = FileSource {
        file: binding.file,
        len: length,
    };
    let mut scanner = Scanner::new(
        binding.file,
        &source,
        Span {
            start: 0,
            end: length,
        },
        memory,
        cancel,
    )?;
    object::read(&mut scanner, binding, &mut rows)?;
    let digest = scanner.reader.finish()?.0;
    binding.stamp.recheck(binding.file).map_err(fixed)?;
    Ok(digest)
}

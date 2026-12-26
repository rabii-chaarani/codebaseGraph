mod prepare;

use super::{CleanupMemory, Parser, ReferenceIssue, Source};
use std::fs::File;
use {
    crate::storage::locks::FixedControlKind, crate::storage::locks::FixedFileStamp,
    crate::storage::maintenance::collection::references::ManifestReferenceContext,
};

use self::prepare::initialize;

pub(crate) fn manifest_reference_context(
    file: &File,
    key: [u8; 32],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<ManifestReferenceContext>, ReferenceIssue> {
    let _floor = memory.reserve(std::mem::size_of::<Parser<'_>>() + 4096)?;
    let stamp = FixedFileStamp::capture(file, FixedControlKind::File)
        .map_err(|_| ReferenceIssue::Unknown)?;
    let source = Source {
        file,
        len: stamp.len(),
    };
    let mut parser = initialize(&source, key, memory, cancel)?;
    parser.manifest()?;
    stamp.recheck(file).map_err(|_| ReferenceIssue::Stale)?;
    Ok(parser.context.map(|context| ManifestReferenceContext {
        stamp,
        path: context[0],
        content_hash: context[1],
        language: context[2],
        partition_id: context[3],
    }))
}

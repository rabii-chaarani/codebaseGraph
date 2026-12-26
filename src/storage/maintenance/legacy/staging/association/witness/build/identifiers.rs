use super::super::super::super::Span;
use super::super::super::identity::{derived_id, support_id, Slice};
use super::{CleanupMemory, Repository, StagingIssue};
use crate::storage::maintenance::inspection::validation::KeyEncoding;

pub(super) struct Ids {
    pub(super) repository: ([u8; 64], usize),
    pub(super) root: ([u8; 64], usize),
    pub(super) contains: ([u8; 64], usize),
}

pub(super) fn source(
    repository: &Repository<'_>,
    memory: &CleanupMemory,
) -> Result<Ids, StagingIssue> {
    let repository_id = text(repository.label, b"Repository", memory)?;
    let root = text(repository.name, b"SourceRoot", memory)?;
    let contains = support_id(
        &repository_id.0[..repository_id.1],
        &root.0[..root.1],
        b"repository_source_root",
        memory,
    )?;
    Ok(Ids {
        repository: repository_id,
        root,
        contains,
    })
}

fn text(
    value: &[u8],
    prefix: &[u8],
    memory: &CleanupMemory,
) -> Result<([u8; 64], usize), StagingIssue> {
    derived_id(
        &Slice(value),
        Span {
            start: 0,
            end: value.len() as u64,
        },
        KeyEncoding::NativeUtf8,
        prefix,
        memory,
    )
    .map_err(Into::into)
}

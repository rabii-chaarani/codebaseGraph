use super::{Facts, LegacyIssue, Span};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::inspection::validation::KeyEncoding;
use crate::storage::maintenance::legacy::association::{id_bytes, Slice};

pub(super) struct Identifier([u8; 64], usize);

impl Identifier {
    pub(super) fn as_slice(&self) -> &[u8] {
        &self.0[..self.1]
    }
}

pub(super) struct Identifiers {
    pub(super) root: Identifier,
    pub(super) repository: Identifier,
    pub(super) file: Identifier,
}

pub(super) fn read(facts: &Facts<'_>) -> Result<Identifiers, LegacyIssue> {
    let root = plain(facts.scope.binding.repository, b"SourceRoot", facts.memory)?;
    let repository = plain(facts.scope.binding.label, b"Repository", facts.memory)?;
    let (bytes, len) = id_bytes(
        facts.bytes,
        facts.scope.record.path,
        KeyEncoding::JsonDecoded,
        b"File",
        facts.memory,
    )?;
    let file = Identifier(bytes, len);
    Ok(Identifiers {
        root,
        repository,
        file,
    })
}

fn plain(value: &[u8], prefix: &[u8], memory: &CleanupMemory) -> Result<Identifier, LegacyIssue> {
    let source = Slice(value);
    let (bytes, len) = id_bytes(
        &source,
        Span {
            start: 0,
            end: value.len() as u64,
        },
        KeyEncoding::NativeUtf8,
        prefix,
        memory,
    )?;
    Ok(Identifier(bytes, len))
}

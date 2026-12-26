use super::{identifiers::Identifiers, Facts, LegacyIssue, Span};
use crate::storage::maintenance::legacy::association::json_literal;

#[derive(Clone, Copy)]
pub(super) enum Role {
    RepositoryRoot,
    RootFile,
}

pub(super) fn read(facts: &Facts<'_>, kind: Span) -> Result<Option<Role>, LegacyIssue> {
    for role in [Role::RepositoryRoot, Role::RootFile] {
        if json_literal(facts.bytes, kind, name(role), facts.memory)? {
            return Ok(Some(role));
        }
    }
    Ok(None)
}

pub(super) fn endpoints(role: Role, ids: &Identifiers) -> (&[u8], &[u8]) {
    match role {
        Role::RepositoryRoot => (ids.repository.as_slice(), ids.root.as_slice()),
        Role::RootFile => (ids.root.as_slice(), ids.file.as_slice()),
    }
}

pub(super) fn name(role: Role) -> &'static [u8] {
    match role {
        Role::RepositoryRoot => b"repository_source_root",
        Role::RootFile => b"source_root_file",
    }
}

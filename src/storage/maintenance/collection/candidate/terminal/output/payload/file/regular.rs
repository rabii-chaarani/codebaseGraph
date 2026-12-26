use super::optional;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::candidate::terminal::output::names::workspace_tombstone;
use crate::storage::maintenance::collection::candidate::CandidateError;
use crate::storage::maintenance::collection::candidate::{absent, io};
use crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts;
use std::fs::File;

pub(super) fn open(
    root: &RootedDirectory,
    parent: &RootedDirectory,
    source: &[u8],
    fact: &WorkspaceOriginFacts,
) -> Result<Option<File>, CandidateError> {
    let tombstone = workspace_tombstone(fact.binding.operation);
    match root.open_readonly_file(&tombstone) {
        Ok(file) => Ok(Some(file)),
        Err(error) if absent(&error) => optional::file(parent.open_readonly_file(source)),
        Err(error) => Err(io(error)),
    }
}

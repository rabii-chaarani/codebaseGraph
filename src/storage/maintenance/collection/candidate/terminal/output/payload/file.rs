mod directory;
mod optional;
mod pin;
mod regular;

use super::Source;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::candidate::terminal::output::context::Context;
use crate::storage::maintenance::collection::candidate::CandidateError;
use crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts;
use std::fs::File;

pub(super) fn open(
    context: &Context<'_>,
    parent: &RootedDirectory,
    source: &Source,
    origin: &WorkspaceOriginFacts,
) -> Result<Option<File>, CandidateError> {
    if source.receipt_only {
        return Ok(None);
    }
    if origin.fifo {
        return pin::open(context.registry, origin);
    }
    if origin.directory {
        return directory::open(parent, source.name());
    }
    regular::open(context.root, parent, source.name(), origin)
}

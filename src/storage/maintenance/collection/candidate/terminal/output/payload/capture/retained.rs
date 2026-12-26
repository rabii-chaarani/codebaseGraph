mod identity;
use super::super::file;
use super::super::Source;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::candidate::terminal::output::context::Context;
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport};
use crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts;
use std::fs::File;

pub(super) fn hold(
    context: &Context<'_>,
    parent: &RootedDirectory,
    source: &Source,
    origin: &WorkspaceOriginFacts,
    report: &mut CandidateReport,
) -> Result<Option<File>, CandidateError> {
    let held = file::open(context, parent, source, origin)?;
    if origin.directory || origin.fifo || origin.control {
        return Ok(held);
    }
    if let Some(file) = &held {
        if !identity::matches(file, &origin.binding)? {
            // Preserve a replacement whose native identity or nonce differs.
            report.unknown = true;
            return Ok(None);
        }
    }
    Ok(held)
}

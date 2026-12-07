mod completed;
mod inspect;
mod retained;

use super::super::receipt::Snapshot;
use super::Observed;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::candidate::terminal::output::context::Context;
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport};
use crate::storage::maintenance::lifecycle::controls::PreparedTerminalWorkspace;

pub(in crate::storage::maintenance::collection::candidate::terminal::output) fn observe(
    context: &Context<'_>,
    parent: &RootedDirectory,
    receipt: &Snapshot<'_>,
    ready: &PreparedTerminalWorkspace,
    report: &mut CandidateReport,
) -> Result<Option<Observed>, CandidateError> {
    let source = super::Source::select(parent, receipt, ready)?;
    let origin = receipt.origin;
    #[cfg(not(unix))]
    if !source.receipt_only && origin.fifo {
        return Ok(None);
    }
    let mut held = retained::hold(context, parent, &source, &origin, report)?;
    let Some(facts) = inspect::payload_facts(&mut held, &origin, context.cancel)? else {
        return Ok(None);
    };
    let origin = completed::origin(receipt, &facts, held.is_some(), context.memory)?;
    Ok(Some(Observed {
        origin,
        source,
        facts,
        held,
    }))
}

mod receipt_state;

use super::super::super::payload::Observed;
use super::super::super::work::evidence::Retirement;
use super::{receipt, CandidateError, Context, MemoryBox, PreparedTerminalWorkspace, TerminalWork};
use crate::storage::maintenance::collection::candidate::terminal::path::WorkspaceParentPath;

pub(super) fn construct(
    context: &Context<'_>,
    ready: MemoryBox<PreparedTerminalWorkspace>,
    name: [u8; 64],
    parent: MemoryBox<WorkspaceParentPath>,
    receipt: &receipt::Snapshot<'_>,
    payload: Observed,
) -> Result<MemoryBox<TerminalWork>, CandidateError> {
    let retirement = Retirement {
        scope: context.scope,
        parent,
        origin: payload.origin,
        source: payload.source,
        receipt: receipt_state::prepare(name, receipt),
        payload: payload.facts,
        stage: 0,
        frame: [0; 512],
    };
    MemoryBox::new(
        TerminalWork {
            ready,
            retirement,
            held_payload: payload.held,
        },
        context.memory,
    )
    .map_err(|_| CandidateError::ResourceLimit)
}

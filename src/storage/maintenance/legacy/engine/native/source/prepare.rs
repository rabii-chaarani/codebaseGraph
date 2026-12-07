use crate::storage::maintenance::legacy::engine::{
    Action, CleanupMemory, LegacyPreparationState, Preparation,
};

use super::super::super::work;
use super::Inputs;
use crate::storage::maintenance::legacy::generations_engine::{prepare_work, LegacyNativeScope};

pub(in super::super) fn prepare(
    source: Inputs<'_>,
    state: &mut LegacyPreparationState,
    mode: LegacyNativeScope,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Preparation {
    let work = prepare_work(
        source.target,
        source.binding,
        source.domain,
        source.expected,
        mode,
        &mut state.native,
        memory,
        cancel,
    )?;
    let action = if let Some(work) = work {
        Action::Native(work)
    } else if state.native.has_parked_payloads() {
        Action::Pending
    } else {
        return Ok(None);
    };
    work::pending(action, memory).map(Some)
}

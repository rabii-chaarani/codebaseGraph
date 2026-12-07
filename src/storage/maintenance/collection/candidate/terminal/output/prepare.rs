mod roots;
mod work;

use super::receipt::Receipt;
use crate::storage::maintenance::collection::budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance::collection::candidate::terminal::output::context::Context;
use crate::storage::maintenance::collection::candidate::terminal::output::work::TerminalWork;
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport};
use crate::storage::maintenance::lifecycle::controls::PreparedTerminalWorkspace;

pub(in crate::storage::maintenance::collection::candidate) fn prepare_terminal_output(
    ready: MemoryBox<PreparedTerminalWorkspace>,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    report: &mut CandidateReport,
) -> Result<Option<MemoryBox<TerminalWork>>, CandidateError> {
    let scope = ready.origin_scope();
    let (root, registry) = roots::open(ready.root(), scope)?;
    let context = Context {
        root: &root,
        registry: &registry,
        scope,
        memory,
        cancel,
    };
    let Some(name) = super::selection::select(&context, report)? else {
        return Ok(None);
    };
    let mut receipt = Receipt::open(&registry, &name)?;
    let _scratch = memory
        .reserve(4096 + std::mem::size_of::<TerminalWork>())
        .map_err(|_| CandidateError::ResourceLimit)?;
    let mut bytes = [0; 4096];
    let Some(snapshot) = receipt.read(&mut bytes, &context, report)? else {
        return Ok(None);
    };
    context.prepare_work(ready, name, &snapshot, report)
}

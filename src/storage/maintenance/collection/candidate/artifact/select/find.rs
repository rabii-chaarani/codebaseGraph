mod visit;

use super::{ArtifactSlot, CandidateError, CandidateReport, WorkCategory};
use crate::storage::maintenance::CursorAddress;

pub(super) struct Selected {
    pub(super) category: WorkCategory,
    pub(super) address: CursorAddress,
}

pub(super) fn after(
    slot: &mut ArtifactSlot,
    category: Option<WorkCategory>,
    cancel: &dyn Fn() -> bool,
    report: &mut CandidateReport,
) -> Result<Option<Selected>, CandidateError> {
    let mut selection = slot.control.cursor.selection();
    visit::entries(&slot.root, &mut selection, category, cancel, report)?;
    report.checked_categories |= 3;
    let Some((category, address)) = selection.selected() else {
        return Ok(None);
    };
    let previous = slot.control.cursor.after(category);
    let wrapped = previous.is_some_and(|previous| address <= previous);
    slot.control.cursor.inspected(category, address);
    report.pending = !wrapped;
    Ok(Some(Selected { category, address }))
}

use super::Witnesses;
use crate::storage::maintenance::inspection::native_projection::{
    scan_native_selected43, NativeUnknown,
};
use crate::storage::maintenance::legacy::association::{
    CleanupMemory, FileSource, ValidationIssue, WitnessEvent, WitnessKey,
};

mod row;

pub(super) fn replay(
    held: &Witnesses<'_>,
    memory: &CleanupMemory,
    emit: &mut dyn FnMut(WitnessEvent<WitnessKey>) -> Result<(), ValidationIssue>,
) -> Result<(), ValidationIssue> {
    let source = FileSource {
        file: held.database,
        len: held.db_stamp.len(),
    };
    let mut failure = None;
    scan_native_selected43(&source, memory, &mut || check_cancel(held), &mut |native| {
        if let Err(issue) = emit(row::event(&native)?) {
            failure = Some(issue);
            return Err(NativeUnknown::UnsupportedLayout);
        }
        Ok(())
    })
    .map(drop)
    .map_err(|_| failure.unwrap_or(ValidationIssue::Schema))
}

fn check_cancel(held: &Witnesses<'_>) -> Result<(), NativeUnknown> {
    if (held.cancel)() {
        return Err(NativeUnknown::Cancelled);
    }
    Ok(())
}

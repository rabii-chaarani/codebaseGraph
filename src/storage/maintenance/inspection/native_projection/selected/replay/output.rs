use super::{NativeSelectedRow, NativeUnknown};
pub(super) struct Output<'a> {
    pub(super) check: &'a mut dyn FnMut() -> Result<(), NativeUnknown>,
    pub(super) emit: &'a mut dyn FnMut(NativeSelectedRow) -> Result<(), NativeUnknown>,
    pub(super) emitted: u64,
}

pub(super) fn accept(output: &mut Output<'_>, row: NativeSelectedRow) -> Result<(), NativeUnknown> {
    (output.emit)(row)?;
    output.emitted = output
        .emitted
        .checked_add(1)
        .ok_or(NativeUnknown::Overflow)?;
    Ok(())
}

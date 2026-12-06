use super::{NativeSelectedRow, NativeUnknown};

pub(super) fn emit(
    row: NativeSelectedRow,
    emit: &mut impl FnMut(NativeSelectedRow) -> Result<(), NativeUnknown>,
    emitted: &mut u64,
) -> Result<(), NativeUnknown> {
    emit(row)?;
    *emitted = emitted.checked_add(1).ok_or(NativeUnknown::Overflow)?;
    Ok(())
}

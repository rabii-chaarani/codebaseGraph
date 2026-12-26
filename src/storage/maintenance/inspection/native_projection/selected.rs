use super::{
    scan_native_header43, trace_native_metadata43, ByteSource, CleanupMemory, NativeSelectedRow,
    NativeUnknown,
};

mod budget;
mod mapping;
mod replay;

/// Visit the four selected native node tables. The caller supplies the check
/// for cancellation and source stability. Any later error revokes the replay.
pub(crate) fn scan_native_selected43<S: ByteSource + ?Sized>(
    source: &S,
    memory: &CleanupMemory,
    check: &mut impl FnMut() -> Result<(), NativeUnknown>,
    emit: &mut impl FnMut(NativeSelectedRow) -> Result<(), NativeUnknown>,
) -> Result<u64, NativeUnknown> {
    check()?;
    let _floor = budget::reserve::<S>(memory)?;
    let header = scan_native_header43(source, memory)?;
    let maps = mapping::resolve(source, memory)?;
    // Complete framing validates every metadata table and version trailer
    // before the first selected row can be emitted.
    trace_native_metadata43(source, memory, &mut |_| check())?;
    check()?;
    let emitted = replay::trace(source, memory, header, &maps, check, emit)?;
    check()?;
    Ok(emitted)
}

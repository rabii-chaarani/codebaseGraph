use super::mapping::SelectedMap;
use super::{ByteSource, CleanupMemory, NativeSelectedRow, NativeUnknown};

mod geometry;
mod group;
mod row_context;
mod table;

pub(super) fn trace<S: ByteSource + ?Sized>(
    source: &S,
    memory: &CleanupMemory,
    header: super::super::NativeHeader43Facts,
    maps: &[SelectedMap; 4],
    check: &mut impl FnMut() -> Result<(), NativeUnknown>,
    emit: &mut impl FnMut(NativeSelectedRow) -> Result<(), NativeUnknown>,
) -> Result<u64, NativeUnknown> {
    let mut reader = geometry::open(source, header)?;
    let tables = reader.u64()?;
    let mut output = output::Output {
        check,
        emit,
        emitted: 0,
    };
    let context = row_context::RowContext::new(source, memory, header);
    for _ in 0..tables {
        (output.check)()?;
        let table = reader.u64()?;
        let groups = reader.u64()?;
        let selected = maps.iter().find(|map| map.table == table).copied();
        table::trace(&mut reader, groups, selected, &context, &mut output)?;
    }
    Ok(output.emitted)
}

mod output;

use super::super::{trace_native_catalog43, CatalogCursor, NativeSelectedTable};
use super::{ByteSource, CleanupMemory, NativeUnknown};

mod observe;

#[derive(Clone, Copy)]
pub(super) struct SelectedMap {
    pub(super) table: u64,
    pub(super) kind: NativeSelectedTable,
    pub(super) properties: [u32; 5],
    pub(super) columns: [u32; 5],
}

pub(super) fn resolve<S: ByteSource + ?Sized>(
    source: &S,
    memory: &CleanupMemory,
) -> Result<[SelectedMap; 4], NativeUnknown> {
    let mut maps = [
        NativeSelectedTable::Repository,
        NativeSelectedTable::SourceRoot,
        NativeSelectedTable::File,
        NativeSelectedTable::Contains,
    ]
    .map(|kind| SelectedMap {
        table: u64::MAX,
        kind,
        properties: [u32::MAX; 5],
        columns: [u32::MAX; 5],
    });
    let matcher = CatalogCursor::new(source, 0, source.len())?;
    trace_native_catalog43(source, memory, &mut |event| {
        observe::event(&matcher, &mut maps, event)
    })?;
    if maps
        .iter()
        .any(|map| map.table == u64::MAX || map.columns.contains(&u32::MAX))
    {
        return Err(NativeUnknown::UnsupportedLayout);
    }
    Ok(maps)
}

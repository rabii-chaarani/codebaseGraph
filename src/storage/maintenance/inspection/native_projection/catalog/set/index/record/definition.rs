use super::{ByteSource, CatalogCursor, CleanupMemory, NativeUnknown};
use crate::storage::maintenance::inspection::validation::Span;

pub(super) struct Definition {
    pub(super) name: Span,
    pub(super) property: u32,
}

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    memory: &CleanupMemory,
) -> Result<Definition, NativeUnknown> {
    let name = reader.text(memory)?;
    if reader.u64()? != 1 {
        return Err(reader.fail(43));
    }
    let property = reader.u32()?;
    let aux = reader.u64()?;
    if aux != 0 {
        return Err(reader.fail(aux));
    }
    Ok(Definition { name, property })
}

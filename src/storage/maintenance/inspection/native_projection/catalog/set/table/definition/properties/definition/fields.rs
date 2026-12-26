use super::{ByteSource, CatalogCursor, CleanupMemory, NativeUnknown};
use crate::storage::maintenance::inspection::native_projection::NativeDefaultFacts;
use crate::storage::maintenance::inspection::validation::Span;

pub(super) struct Fields {
    pub(super) name: Span,
    pub(super) logical: u8,
    pub(super) physical: u8,
    pub(super) default: NativeDefaultFacts,
}

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    memory: &CleanupMemory,
) -> Result<Fields, NativeUnknown> {
    let name = reader.text(memory)?;
    let datatype = reader.primitive()?;
    let default = reader.literal(memory, datatype)?;
    Ok(Fields {
        name,
        logical: datatype.0,
        physical: datatype.1,
        default,
    })
}

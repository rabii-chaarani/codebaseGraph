use super::super::{ByteSource, CatalogCursor, NativePrimitiveMetadata, NativeUnknown};

mod children;
mod header;
mod ranges;

pub(in super::super) use ranges::check_selected_segment_ranges;

#[derive(Clone, Copy)]
pub(in super::super) struct StringSegment {
    pub(in super::super) logical: u8,
    pub(in super::super) physical: u8,
    pub(in super::super) parent: NativePrimitiveMetadata,
    pub(in super::super) null: Option<NativePrimitiveMetadata>,
    pub(in super::super) index: NativePrimitiveMetadata,
    pub(in super::super) offsets: NativePrimitiveMetadata,
    pub(in super::super) data: NativePrimitiveMetadata,
}

impl<S: ByteSource + ?Sized> CatalogCursor<'_, S> {
    pub(in super::super) fn string_segment(
        &mut self,
        available: u64,
    ) -> Result<StringSegment, NativeUnknown> {
        let head = header::read(self, available)?;
        let [index, offsets, data] = children::read(self, available)?;
        if index.values != head.parent.values
            || head
                .null
                .is_some_and(|null| null.values != head.parent.values)
        {
            return Err(self.fail(113));
        }
        Ok(StringSegment {
            logical: head.datatype.0,
            physical: head.datatype.1,
            parent: head.parent,
            null: head.null,
            index,
            offsets,
            data,
        })
    }
}

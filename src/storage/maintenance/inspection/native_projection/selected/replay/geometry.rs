use super::super::super::NativeHeader43Facts;
use super::super::super::{CatalogCursor, PAGE_BYTES};
use super::{ByteSource, NativeUnknown};

pub(super) fn open<S: ByteSource + ?Sized>(
    source: &S,
    header: NativeHeader43Facts,
) -> Result<CatalogCursor<'_, S>, NativeUnknown> {
    let catalog = u64::from(header.catalog.start);
    let metadata = u64::from(header.metadata.start);
    let catalog_end = catalog + u64::from(header.catalog.count);
    let metadata_end = metadata + u64::from(header.metadata.count);
    let pages = u64::from(header.data_file_pages);
    if catalog == 0 || metadata == 0 || pages == 0 || catalog_end > pages || metadata_end > pages {
        return Err(NativeUnknown::InvalidRange);
    }
    if catalog < metadata_end && metadata < catalog_end {
        return Err(NativeUnknown::InvalidRange);
    }
    CatalogCursor::new(source, metadata * PAGE_BYTES, metadata_end * PAGE_BYTES)
}

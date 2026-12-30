mod checkpoint;
use super::page_io::read_exact_at;
use super::{
    ByteSource, CleanupMemory, NativeHeader43Facts, NativeUnknown, ValidationIssue, PAGE_BYTES,
};
pub(crate) use checkpoint::matches_checkpoint;

mod layout;

pub(super) const HEADER_BYTES: usize = 49;

/// Parse the 49-byte format2 header for storage43 with 4096-byte pages,
/// no debug fields, and little-endian encoding.
pub(crate) fn scan_native_header43<S: ByteSource + ?Sized>(
    source: &S,
    account: &CleanupMemory,
) -> Result<NativeHeader43Facts, NativeUnknown> {
    let floor = HEADER_BYTES
        .checked_add(std::mem::size_of::<NativeHeader43Facts>())
        .and_then(|n| n.checked_add(128))
        .ok_or(NativeUnknown::Overflow)?;
    let _reservation = account.reserve(floor).map_err(ValidationIssue::from)?;
    let available_pages = page_count(source.len())?;
    let mut bytes = [0; HEADER_BYTES];
    read_exact_at(source, 0, &mut bytes)?;
    layout::decode(&bytes, available_pages)
}

fn page_count(length: u64) -> Result<u64, NativeUnknown> {
    if length < HEADER_BYTES as u64 {
        return Err(NativeUnknown::Truncated);
    }
    if !length.is_multiple_of(PAGE_BYTES) {
        return Err(NativeUnknown::UnsupportedLayout);
    }
    Ok(length / PAGE_BYTES)
}

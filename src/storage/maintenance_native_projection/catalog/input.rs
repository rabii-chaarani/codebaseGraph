use super::super::{scan_native_header43, INVALID_PAGE, PAGE_BYTES};
use super::{ByteSource, CleanupMemory, NativeUnknown};

mod budget;

pub(super) use budget::reserve;

pub(super) fn locate<S: ByteSource + ?Sized>(
    source: &S,
    memory: &CleanupMemory,
) -> Result<(u64, u64), NativeUnknown> {
    let header = scan_native_header43(source, memory)?;
    if header.catalog.start == INVALID_PAGE {
        return Err(NativeUnknown::UnsupportedLayout);
    }
    let start = u64::from(header.catalog.start)
        .checked_mul(PAGE_BYTES)
        .ok_or(NativeUnknown::Overflow)?;
    let end = u64::from(header.catalog.count)
        .checked_mul(PAGE_BYTES)
        .and_then(|n| start.checked_add(n))
        .ok_or(NativeUnknown::Overflow)?;
    Ok((start, end))
}

use super::{NativePageRange, NativeUnknown};

pub(super) const PAGE_BYTES: u64 = 4096;
pub(super) const INVALID_PAGE: u32 = u32::MAX;

pub(super) fn check_range(range: NativePageRange, pages: u64) -> Result<(), NativeUnknown> {
    if range.start == INVALID_PAGE {
        return if range.count == 0 {
            Ok(())
        } else {
            Err(NativeUnknown::InvalidRange)
        };
    }
    let start = u64::from(range.start);
    let count = u64::from(range.count);
    if count == 0 || start >= pages || count > pages - start {
        return Err(NativeUnknown::InvalidRange);
    }
    start
        .checked_mul(PAGE_BYTES)
        .and_then(|s| count.checked_mul(PAGE_BYTES).and_then(|n| s.checked_add(n)))
        .ok_or(NativeUnknown::Overflow)?;
    Ok(())
}

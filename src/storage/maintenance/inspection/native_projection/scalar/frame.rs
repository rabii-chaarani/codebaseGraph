use super::NativeUnknown;

pub(super) fn constant(min: u64, max: u64) -> Result<u64, NativeUnknown> {
    if min == max {
        Ok(min)
    } else {
        Err(NativeUnknown::InvalidRange)
    }
}

pub(super) fn packing(
    compression: u8,
    bits: u8,
    min: u64,
    max: u64,
) -> Result<(u32, u64), NativeUnknown> {
    match compression {
        0 if bits != 1 => Ok((u32::from(bits), 0)),
        2 if bits == 1 => Ok((1, 0)),
        1 if bits != 1 => Ok(bitpacked_frame(min, max)),
        _ => Err(NativeUnknown::UnsupportedLayout),
    }
}

fn bitpacked_frame(min: u64, max: u64) -> (u32, u64) {
    let full = 64 - max.leading_zeros();
    let delta = 64 - (max - min).leading_zeros();
    if min > 0 && delta < full {
        (delta, min)
    } else {
        (full, 0)
    }
}

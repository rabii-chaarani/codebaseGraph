use super::super::{NativePrimitiveMetadata, NativeUnknown};

pub(in crate::storage::maintenance::inspection::native_projection) fn unsigned_bounds(
    metadata: NativePrimitiveMetadata,
    bits: u8,
) -> Result<(u64, u64), NativeUnknown> {
    if !matches!(bits, 1 | 8 | 32 | 64) {
        return Err(NativeUnknown::UnsupportedLayout);
    }
    let bytes = usize::from(bits.div_ceil(8));
    if metadata.min[bytes..].iter().any(|v| *v != 0)
        || metadata.max[bytes..].iter().any(|v| *v != 0)
    {
        return Err(NativeUnknown::UnsupportedLayout);
    }
    let min = u64::from_le_bytes(metadata.min[..8].try_into().unwrap());
    let max = u64::from_le_bytes(metadata.max[..8].try_into().unwrap());
    if min > max || (bits == 1 && max > 1) {
        return Err(NativeUnknown::InvalidRange);
    }
    Ok((min, max))
}

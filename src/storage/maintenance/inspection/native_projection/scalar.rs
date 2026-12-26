use super::{ByteSource, NativeDataScratch, NativePrimitiveMetadata, NativeUnknown};

mod bounds;
mod frame;
mod packed;

pub(super) use bounds::unsigned_bounds;

pub(super) fn scalar<S: ByteSource + ?Sized>(
    source: &S,
    scratch: &mut NativeDataScratch,
    metadata: NativePrimitiveMetadata,
    bits: u8,
    ordinal: u64,
) -> Result<u64, NativeUnknown> {
    if ordinal >= metadata.values {
        return Err(NativeUnknown::InvalidRange);
    }
    let (min, max) = unsigned_bounds(metadata, bits)?;
    if metadata.compression == 3 {
        return frame::constant(min, max);
    }
    let (width, offset) = frame::packing(metadata.compression, bits, min, max)?;
    let packed = packed::Position::new(metadata, bits, width, ordinal)?;
    let value = packed.read(source, scratch, offset)?;
    // Compressed extrema define the frame and must cover every decoded value.
    if metadata.compression != 0 && (value < min || value > max) {
        return Err(NativeUnknown::InvalidRange);
    }
    Ok(value)
}

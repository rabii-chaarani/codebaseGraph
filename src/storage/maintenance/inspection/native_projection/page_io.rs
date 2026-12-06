use super::{ByteSource, NativeUnknown};

pub(super) fn read_exact_at<S: ByteSource + ?Sized>(
    source: &S,
    base: u64,
    out: &mut [u8],
) -> Result<(), NativeUnknown> {
    let mut filled = 0;
    while filled < out.len() {
        let offset = base
            .checked_add(filled as u64)
            .ok_or(NativeUnknown::Overflow)?;
        let count = source.read_at(offset, &mut out[filled..])?;
        if count == 0 || count > out.len() - filled {
            return Err(NativeUnknown::Truncated);
        }
        filled += count;
    }
    Ok(())
}

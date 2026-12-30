use crate::error::NativeError;
use std::io::{self, BufWriter, Write};

#[derive(Default)]
struct Count(u64);

mod count;
pub(in crate::artifact_store) fn write(
    output: impl Write,
    value: &impl serde::Serialize,
) -> Result<(), NativeError> {
    let mut count = Count::default();
    serde_json::to_writer_pretty(&mut count, value)?;
    let mut codec = zstd_native::Encoder::new(output, 3);
    codec.set_checksum(true)?;
    codec.set_pledged_src_size(Some(count.0))?;
    let mut buffer = BufWriter::with_capacity(super::super::ARTIFACT_IO_BUFFER_BYTES, codec);
    serde_json::to_writer_pretty(&mut buffer, value)?;
    buffer.into_inner().map_err(|e| e.into_error())?.finish()?;
    Ok(())
}

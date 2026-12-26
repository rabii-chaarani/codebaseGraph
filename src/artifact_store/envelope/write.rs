use super::*;
use sha2::{Digest, Sha256};
use std::io::BufWriter;
impl Write for AcceptedWriter<'_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let n = self.file.write(bytes)?;
        self.hash.update(&bytes[..n]);
        self.len = self
            .len
            .checked_add(n as u64)
            .ok_or(std::io::ErrorKind::InvalidData)?;
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}
pub(in crate::artifact_store) fn write_envelope_file_and_sync(
    file: &mut File,
    artifact_key: &str,
    partition_payload_sha256: &str,
    partition: &GraphPartition,
) -> Result<(u64, [u8; 32]), NativeError> {
    let accepted = AcceptedWriter {
        file,
        hash: Sha256::new(),
        len: 0,
    };
    let mut writer = BufWriter::with_capacity(ARTIFACT_IO_BUFFER_BYTES, accepted);
    write_envelope(
        &mut writer,
        artifact_key,
        partition_payload_sha256,
        partition,
    )?;
    writer.flush()?;
    writer.get_mut().file.sync_all()?;
    let accepted = writer
        .into_inner()
        .map_err(|error| NativeError::Io(error.into_error()))?;
    Ok((accepted.len, accepted.hash.finalize().into()))
}

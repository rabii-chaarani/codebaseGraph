use super::*;
use crate::artifact_store::keys::hex_lower;
use sha2::Digest;
impl Write for DigestWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.hasher.update(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl DigestWriter {
    fn finish(self) -> String {
        hex_lower(self.hasher.finalize().as_ref())
    }
}

pub(in crate::artifact_store) fn partition_payload_sha256(
    partition: &GraphPartition,
) -> Result<String, NativeError> {
    let mut writer = DigestWriter::default();
    serde_json::to_writer(&mut writer, partition)?;
    Ok(writer.finish())
}

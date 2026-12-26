use super::BackupAddress;

impl BackupAddress {
    pub(crate) fn name(&self) -> &[u8] {
        &self.name[..usize::from(self.len)]
    }

    pub(in crate::storage::maintenance::collection::backup) fn canonical(&self) -> [u8; 64] {
        let mut bytes = [0; 64];
        for (index, byte) in self.key.iter().enumerate() {
            bytes[index * 2] = b"0123456789abcdef"[usize::from(byte >> 4)];
            bytes[index * 2 + 1] = b"0123456789abcdef"[usize::from(byte & 15)];
        }
        bytes
    }
}

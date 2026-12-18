use super::{creators, WorkspaceControl};

impl WorkspaceControl {
    pub(crate) fn encode(self) -> [u8; 456] {
        let mut bytes = [0; 456];
        bytes[..8].copy_from_slice(b"CGWCTL01");
        bytes[8] = self.phase as u8;
        bytes[9] = self.disposition as u8;
        let counters = [
            self.source_epoch,
            self.admission_epoch,
            self.child_generation,
            self.registered,
            self.closed,
            self.sealed_source,
        ];
        for (field, value) in bytes[16..64]
            .as_chunks_mut::<8>()
            .0
            .iter_mut()
            .zip(counters)
        {
            field.copy_from_slice(&value.to_le_bytes());
        }
        bytes[64..96].copy_from_slice(&self.metadata_seal);
        creators::encode(&mut bytes[96..], self.metadata_creators);
        bytes
    }
}

use super::{FixedControlKind, FixedFileStamp};

impl FixedFileStamp {
    pub(crate) fn binding_digest(&self) -> [u8; 32] {
        use sha2::{Digest, Sha256};
        let mut hash = Sha256::new();
        let (a, b) = self.identity.fixed_words();
        hash.update(a.to_le_bytes());
        hash.update(b.to_le_bytes());
        hash.update(self.len.to_le_bytes());
        hash.update(self.links.to_le_bytes());
        hash.update([match self.kind {
            FixedControlKind::File => 0,
            FixedControlKind::Directory => 1,
        }]);
        for part in self.modified.into_iter().chain(self.changed) {
            hash.update(part.to_le_bytes());
        }
        hash.finalize().into()
    }
}

mod decode;

use super::{FixedControlKind, FixedFileStamp};

impl FixedFileStamp {
    pub(crate) fn encode_checkpoint(&self, out: &mut [u8; 80]) {
        out.fill(0);
        out[..8].copy_from_slice(&1u64.to_le_bytes());
        let (a, b) = self.identity.fixed_words();
        out[8..16].copy_from_slice(&a.to_le_bytes());
        out[16..24].copy_from_slice(&b.to_le_bytes());
        out[24] = match self.kind {
            FixedControlKind::File => 0,
            FixedControlKind::Directory => 1,
        };
        out[32..40].copy_from_slice(&self.len.to_le_bytes());
        out[40..48].copy_from_slice(&self.links.to_le_bytes());
        for (index, value) in self.modified.into_iter().chain(self.changed).enumerate() {
            out[48 + index * 8..56 + index * 8].copy_from_slice(&value.to_le_bytes());
        }
    }
}

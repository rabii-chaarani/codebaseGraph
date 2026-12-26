use super::{put, Digest, Ledger, Sha256, BYTES};

impl Ledger {
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) fn encode(
        self,
    ) -> [u8; BYTES] {
        let mut b = [0; BYTES];
        b[..8].copy_from_slice(b"CGLCOV01");
        b[8] = self.index as u8;
        for (off, id) in [
            (16, self.binding.managed),
            (32, self.binding.artifact),
            (48, self.binding.writer),
            (64, self.binding.coordination),
        ] {
            put(&mut b[off..off + 16], id);
        }
        b[80..112].copy_from_slice(&self.binding.nonce);
        b[112..144].copy_from_slice(&self.operation);
        b[144..176].copy_from_slice(&self.binding.scope);
        for (i, id) in self.ids.into_iter().enumerate() {
            put(&mut b[176 + i * 16..192 + i * 16], id);
        }
        let digest = Sha256::digest(&b[..BYTES - 32]);
        b[BYTES - 32..].copy_from_slice(&digest);
        b
    }
}

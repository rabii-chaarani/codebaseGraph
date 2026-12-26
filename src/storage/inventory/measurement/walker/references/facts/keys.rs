use super::Facts;

impl Facts {
    pub(super) fn key(&mut self, digest: [u8; 32]) {
        self.want_files = self.depth == 1 && digest == self.files_hash;
        self.want_schema = self.depth == 1 && digest == self.schema_hash;
        self.want_key = self.files && self.depth == 3 && digest == self.key_hash;
        if self.want_key {
            self.valid &= !self.entry_key_seen;
            self.entry_key_seen = true;
        }
    }
}

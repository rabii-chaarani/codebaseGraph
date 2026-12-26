//! The root selector supplies a validated generation ID. Keep the
//! directory basename inline so categorizing each entry needs no path
//! or string allocation.
pub(in crate::storage::inventory::measurement) struct ActiveName {
    bytes: [u8; 132],
    len: usize,
}

impl Default for ActiveName {
    fn default() -> Self {
        Self {
            bytes: [0; 132],
            len: 0,
        }
    }
}

impl ActiveName {
    pub(in crate::storage::inventory::measurement) fn set(&mut self, id: &str) {
        // The selector validates the ID before it reaches this buffer.
        // Preserve the encoded basename used by the rooted directory API.
        self.bytes[..4].copy_from_slice(b"gen-");
        self.bytes[4..4 + id.len()].copy_from_slice(id.as_bytes());
        self.len = 4 + id.len();
    }

    pub(in crate::storage::inventory::measurement) fn get(&self) -> &[u8] {
        // An unreadable selector leaves this empty, so no generation matches.
        &self.bytes[..self.len]
    }
}

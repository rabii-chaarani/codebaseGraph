use super::RetirementLeaf;

impl RetirementLeaf {
    /// Lossless fixed native component. Random operation identity is checked
    /// together with the exact expected physical leaf, never by name alone.
    pub(crate) fn tombstone(&self) -> [u8; 73] {
        let mut name = [0; 73];
        name[..9].copy_from_slice(b".retired-");
        let digits = b"0123456789abcdef";
        for (i, b) in self.operation.iter().enumerate() {
            name[9 + i * 2] = digits[(b >> 4) as usize];
            name[10 + i * 2] = digits[(b & 15) as usize];
        }
        name
    }
}

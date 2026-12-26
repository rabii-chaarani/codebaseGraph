use super::{Hash, Prefix};

impl Prefix {
    pub(in super::super::super) fn matches(&self, hash: &Hash) -> bool {
        let whole = self.bits / 8;
        hash[..whole] == self.bytes[..whole]
            && (self.bits.is_multiple_of(8)
                || ((hash[whole] ^ self.bytes[whole]) & (0xff << (8 - self.bits % 8))) == 0)
    }
}

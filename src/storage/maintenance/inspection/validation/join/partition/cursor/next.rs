use super::Prefix;

impl Prefix {
    pub(in super::super::super) fn can_split(&self) -> bool {
        self.bits < 256
    }

    pub(in super::super::super) fn extend(&mut self) {
        debug_assert!(self.can_split());
        let index = self.bits;
        self.bits += 1;
        self.bytes[index / 8] &= !mask(index);
    }

    pub(in super::super::super) fn sibling(&mut self) -> bool {
        while self.bits > 0 {
            let index = self.bits - 1;
            let byte = &mut self.bytes[index / 8];
            let bit = mask(index);
            if *byte & bit == 0 {
                *byte |= bit;
                return true;
            }
            *byte &= !bit;
            self.bits -= 1;
        }
        false
    }
}

fn mask(index: usize) -> u8 {
    0x80 >> (index % 8)
}

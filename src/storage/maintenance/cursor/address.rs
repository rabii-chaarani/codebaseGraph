use super::{CursorAddress, ADDRESS_BYTES};

impl CursorAddress {
    pub(crate) fn from_short(short: [u8; 64]) -> Self {
        let mut address = [0; ADDRESS_BYTES];
        address[..64].copy_from_slice(&short);
        Self(address)
    }
    pub(crate) fn as_short(self) -> Option<[u8; 64]> {
        if self.0[64..].iter().any(|byte| *byte != 0) {
            return None;
        }
        let mut short = [0; 64];
        short.copy_from_slice(&self.0[..64]);
        Some(short)
    }
}

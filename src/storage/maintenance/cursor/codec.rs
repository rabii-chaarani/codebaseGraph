use sha2::{Digest, Sha256};

use super::{CursorAddress, CursorFailure, MaintenanceCursor, ADDRESS_BYTES, CATEGORIES};

mod entries;

pub(super) const BODY_BYTES: usize = 8 + 32 + 1 + CATEGORIES * (1 + ADDRESS_BYTES);
pub(crate) const CURSOR_BYTES: usize = BODY_BYTES + 32;
const MAGIC: &[u8; 8] = b"CGMC0002";

impl MaintenanceCursor {
    pub(crate) fn encode(&self) -> [u8; CURSOR_BYTES] {
        let mut bytes = [0u8; CURSOR_BYTES];
        bytes[..8].copy_from_slice(MAGIC);
        bytes[8..40].copy_from_slice(&self.installation);
        bytes[40] = self.next_category;
        for (index, address) in self.after.iter().enumerate() {
            if let Some(address) = address {
                let offset = 41 + index * (1 + ADDRESS_BYTES);
                bytes[offset] = 1;
                bytes[offset + 1..offset + 1 + ADDRESS_BYTES].copy_from_slice(&address.0);
            }
        }
        let hash = Sha256::digest(&bytes[..BODY_BYTES]);
        bytes[BODY_BYTES..].copy_from_slice(&hash);
        bytes
    }
    pub(crate) fn decode(
        bytes: &[u8; CURSOR_BYTES],
        installation: [u8; 32],
    ) -> Result<Self, CursorFailure> {
        if &bytes[..8] != MAGIC
            || bytes[40] as usize >= CATEGORIES
            || bytes[BODY_BYTES..] != Sha256::digest(&bytes[..BODY_BYTES])[..]
        {
            return Err(CursorFailure::Corrupt);
        }
        if bytes[8..40] != installation {
            return Err(CursorFailure::DifferentInstallation);
        }

        Ok(Self {
            installation,
            next_category: bytes[40],
            after: entries::decode(bytes)?,
        })
    }
}

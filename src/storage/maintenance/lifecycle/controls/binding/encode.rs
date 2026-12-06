use super::super::{finish, identity_into, ControlFailure, BINDING_BYTES};
use super::{PublisherBinding, BINDING_MAGIC};

impl PublisherBinding {
    pub(crate) fn encode(&self, bytes: &mut [u8]) -> Result<(), ControlFailure> {
        if bytes.len() != BINDING_BYTES {
            return Err(ControlFailure::Size);
        }
        bytes.fill(0);
        bytes[..8].copy_from_slice(BINDING_MAGIC);
        bytes[8..16].copy_from_slice(&1u64.to_le_bytes());
        bytes[16..48].copy_from_slice(&self.incarnation);
        for (offset, identity) in [
            (48, self.root),
            (64, self.coordination),
            (80, self.data[0]),
            (96, self.data[1]),
            (112, self.selector),
        ] {
            identity_into(&mut bytes[offset..offset + 16], identity);
        }
        if let Some(stream) = self.stream {
            bytes[128..136].copy_from_slice(&1u64.to_le_bytes());
            identity_into(&mut bytes[136..152], stream);
        }
        finish(bytes);
        Ok(())
    }
}

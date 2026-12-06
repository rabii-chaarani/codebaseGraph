use super::super::{identity_from, number, ControlFailure, BINDING_BYTES};
use super::{PublisherBinding, BINDING_MAGIC};
use sha2::{Digest, Sha256};

mod stream;

impl PublisherBinding {
    pub(crate) fn decode(bytes: &[u8]) -> Result<Self, ControlFailure> {
        if bytes.len() != BINDING_BYTES {
            return Err(ControlFailure::Size);
        }
        if &bytes[..8] != BINDING_MAGIC || number(&bytes[8..16]) != 1 {
            return Err(ControlFailure::Version);
        }
        if Sha256::digest(&bytes[..BINDING_BYTES - 32]).as_slice() != &bytes[BINDING_BYTES - 32..] {
            return Err(ControlFailure::Checksum);
        }
        if bytes[152..BINDING_BYTES - 32].iter().any(|b| *b != 0) {
            return Err(ControlFailure::Size);
        }
        let stream = stream::decode(bytes)?;
        Ok(Self {
            root: identity_from(&bytes[48..64]),
            coordination: identity_from(&bytes[64..80]),
            data: [
                identity_from(&bytes[80..96]),
                identity_from(&bytes[96..112]),
            ],
            selector: identity_from(&bytes[112..128]),
            stream,
            incarnation: bytes[16..48].try_into().unwrap(),
        })
    }
}

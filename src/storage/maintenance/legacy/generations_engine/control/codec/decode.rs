use super::super::super::invalid;
use super::{links, Control, LegacyClosedVersion, LegacyNativeScope, BYTES, CURSOR_BYTES};
use crate::storage::locks::FixedControlError;

mod member;
mod shape;

impl Control {
    pub(in super::super::super) fn decode(bytes: &[u8]) -> Result<Self, FixedControlError> {
        let bytes: &[u8; BYTES] = bytes.try_into().map_err(|_| invalid())?;
        shape::validate(bytes)?;
        let control = Self {
            mode: mode(bytes[8]),
            stage: bytes[9],
            cache_started: bytes[11] != 0,
            member_len: bytes[10],
            index: u16::from_le_bytes(bytes[12..14].try_into().unwrap()),
            source: LegacyClosedVersion::decode_checkpoint(bytes[16..528].try_into().unwrap())?,
            member: bytes[528..656].try_into().unwrap(),
            offset: u64::from_le_bytes(bytes[656..664].try_into().unwrap()),
            frame: bytes[664..696].try_into().unwrap(),
            key: bytes[696..728].try_into().unwrap(),
            stamp: links::stamp(bytes[728..808].try_into().unwrap())?,
            digest: bytes[808..840].try_into().unwrap(),
            parent: links::read(bytes[840..856].try_into().unwrap()),
            directory: links::read(bytes[856..872].try_into().unwrap()),
            cursor: bytes[872..872 + CURSOR_BYTES].try_into().unwrap(),
        };
        member::validate(&control)?;
        Ok(control)
    }
}

fn mode(byte: u8) -> LegacyNativeScope {
    if byte == 0 {
        LegacyNativeScope::ManagedGeneration
    } else {
        LegacyNativeScope::DefaultDirect
    }
}

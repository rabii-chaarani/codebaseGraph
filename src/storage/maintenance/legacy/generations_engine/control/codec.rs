use super::{Control, LegacyClosedVersion, LegacyNativeScope, BYTES, CURSOR_BYTES, MAGIC};
use crate::storage::locks::FixedControlError;

mod decode;
mod encode;
mod links;

pub(crate) fn is_native_payload(bytes: &[u8]) -> bool {
    bytes.starts_with(MAGIC)
}

pub(crate) fn native_payload_mode(bytes: &[u8]) -> Result<LegacyNativeScope, FixedControlError> {
    Control::decode(bytes).map(|control| control.mode)
}

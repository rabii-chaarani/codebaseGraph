use super::{ByteSource, Input, KeyBytes, ValidationIssue};

impl<S: ByteSource + ?Sized> KeyBytes for Input<'_, S> {
    fn next_key_byte(&mut self) -> Result<Option<u8>, ValidationIssue> {
        match self {
            Self::Native(reader) => reader.next_key_byte(),
            Self::Json(reader) => reader.next_key_byte(),
        }
    }
}

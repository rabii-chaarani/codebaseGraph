use crate::error::NativeError;

use crate::storage::layout::generation::identifier::valid as valid_generation_id;

pub(crate) fn gen_name(id: &[u8; 128], len: u8) -> Result<([u8; 132], usize), NativeError> {
    let len = usize::from(len);
    if len == 0 || len > id.len() {
        return Err(NativeError::InvalidInput(
            "invalid_generation_component".into(),
        ));
    }
    if !valid_generation_id(&id[..len]) || id[len..].iter().any(|b| *b != 0) {
        return Err(NativeError::InvalidInput(
            "invalid_generation_component".into(),
        ));
    }
    let mut name = [0; 132];
    name[..4].copy_from_slice(b"gen-");
    name[4..4 + len].copy_from_slice(&id[..len]);
    Ok((name, len + 4))
}

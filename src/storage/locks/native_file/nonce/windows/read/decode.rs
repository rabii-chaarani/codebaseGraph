use crate::storage::locks::native_file::nonce::windows::NAME;

pub(super) fn decode_nonce(bytes: &[u8; 128], returned: usize) -> Option<[u8; 32]> {
    let mut nonce = [0; 32];
    let name_len = bytes[5] as usize;
    let value_len = u16::from_le_bytes(bytes[6..8].try_into().unwrap()) as usize;
    if returned < 8 + name_len + 1 + value_len
        || name_len != NAME.len()
        || value_len != 32
        || bytes[8..8 + name_len] != *NAME
    {
        return None;
    }
    nonce.copy_from_slice(&bytes[9 + name_len..41 + name_len]);
    Some(nonce)
}

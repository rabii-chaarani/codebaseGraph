use super::{CursorAddress, CursorFailure, ADDRESS_BYTES, CATEGORIES, CURSOR_BYTES};

pub(super) fn decode(
    bytes: &[u8; CURSOR_BYTES],
) -> Result<[Option<CursorAddress>; CATEGORIES], CursorFailure> {
    let mut addresses = [None; CATEGORIES];
    for (index, after) in addresses.iter_mut().enumerate() {
        let offset = 41 + index * (1 + ADDRESS_BYTES);
        match bytes[offset] {
            0 if bytes[offset + 1..offset + 1 + ADDRESS_BYTES]
                .iter()
                .all(|byte| *byte == 0) => {}
            1 => {
                let mut address = [0u8; ADDRESS_BYTES];
                address.copy_from_slice(&bytes[offset + 1..offset + 1 + ADDRESS_BYTES]);
                *after = Some(CursorAddress(address));
            }
            _ => return Err(CursorFailure::Corrupt),
        }
    }

    Ok(addresses)
}

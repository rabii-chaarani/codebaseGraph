use super::super::super::super::key::lower_hex;

pub(super) fn earlier(entry: &[u8], selected: Option<&[u8; 64]>) -> bool {
    entry.len() == 64 && lower_hex(entry) && selected.is_none_or(|name| entry < name.as_slice())
}

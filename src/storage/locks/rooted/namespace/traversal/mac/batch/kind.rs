use std::io;

pub(super) fn known_non_directory(record: &[u8], directories_only: bool) -> io::Result<bool> {
    let returned = u32::from_ne_bytes(record[4..8].try_into().unwrap());
    if !directories_only || returned & libc::ATTR_CMN_OBJTYPE == 0 {
        return Ok(false);
    }
    if record.len() < 36 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    // Darwin vnode_type_t: VNON=0, VREG=1, VDIR=2. An unavailable type
    // falls back to the verified directory open.
    let kind = u32::from_ne_bytes(record[32..36].try_into().unwrap());
    Ok(kind != 0 && kind != 2)
}

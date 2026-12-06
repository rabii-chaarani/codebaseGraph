mod timestamp;

pub(in crate::storage::maintenance::legacy::association) fn hex(key: [u8; 32]) -> [u8; 64] {
    let mut out = [0; 64];
    let digits = b"0123456789abcdef";
    for (i, b) in key.iter().enumerate() {
        out[2 * i] = digits[(b >> 4) as usize];
        out[2 * i + 1] = digits[(b & 15) as usize];
    }
    out
}

pub(in crate::storage::maintenance::legacy::association) fn backup_name(
    key: [u8; 32],
    name: &[u8],
) -> bool {
    if name.len() < 76
        || name.len() > 114
        || &name[..10] != b".replaced-"
        || name[10..74] != hex(key)
        || name[74] != b'-'
    {
        return false;
    }
    timestamp::valid(&name[75..])
}

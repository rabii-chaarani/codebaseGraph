mod digest;

use crate::storage::maintenance::lifecycle::retirement::DirectLayout;

pub(in crate::storage::maintenance::lifecycle::retirement) fn component(
    layout: &DirectLayout,
) -> (Vec<u8>, [u8; 64]) {
    let fixed = hex_key(&digest::pair_digest(layout));
    let short = std::str::from_utf8(&fixed).expect("hex ASCII");
    (
        format!(".direct-retirement-{short}.log").into_bytes(),
        fixed,
    )
}

pub(in crate::storage::maintenance::lifecycle::retirement) fn hex_key(
    digest: &[u8; 32],
) -> [u8; 64] {
    let mut fixed = [0; 64];
    let digits = b"0123456789abcdef";
    for (i, byte) in digest.iter().enumerate() {
        fixed[i * 2] = digits[(byte >> 4) as usize];
        fixed[i * 2 + 1] = digits[(byte & 15) as usize];
    }
    fixed
}

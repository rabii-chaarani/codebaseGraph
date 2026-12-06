use crate::storage::locks::FileIdentity;

const START: usize = 24;
const WIDTH: usize = 16;

pub(super) fn write(out: &mut [u8; 512], index: usize, identity: FileIdentity) {
    let position = START + index * WIDTH;
    let (first, second) = identity.fixed_words();
    out[position..position + 8].copy_from_slice(&first.to_le_bytes());
    out[position + 8..position + WIDTH].copy_from_slice(&second.to_le_bytes());
}

pub(super) fn read(input: &[u8; 512], index: usize) -> FileIdentity {
    let bytes = record(input, index);
    FileIdentity::from_fixed_words(
        u64::from_le_bytes(bytes[..8].try_into().unwrap()),
        u64::from_le_bytes(bytes[8..].try_into().unwrap()),
    )
}

pub(super) fn record(input: &[u8; 512], index: usize) -> &[u8] {
    let position = START + index * WIDTH;
    &input[position..position + WIDTH]
}

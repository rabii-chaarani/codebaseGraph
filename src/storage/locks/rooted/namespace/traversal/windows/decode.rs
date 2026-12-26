mod transcode;

use std::io;

pub(super) fn filename(bytes: &mut [u8]) -> io::Result<&[u8]> {
    let length = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    if length > bytes.len() - 12 || !length.is_multiple_of(2) || length > 2036 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    // The decoded name uses the disjoint second half of the same scratch.
    let (input, output) = bytes.split_at_mut(2048);
    transcode::decode_utf16(&input[12..12 + length], output)
}

use std::io;

pub(super) fn decode_utf16<'a>(input: &[u8], output: &'a mut [u8]) -> io::Result<&'a [u8]> {
    let mut written = 0usize;
    for scalar in char::decode_utf16(
        input
            .as_chunks::<2>()
            .0
            .iter()
            .map(|unit| u16::from_le_bytes(unit.try_into().unwrap())),
    ) {
        let scalar = scalar.map_err(|_| std::io::ErrorKind::InvalidData)?;
        let mut encoded = [0u8; 4];
        let text = scalar.encode_utf8(&mut encoded).as_bytes();
        let end = written
            .checked_add(text.len())
            .ok_or(std::io::ErrorKind::InvalidData)?;
        if end > output.len() {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        output[written..end].copy_from_slice(text);
        written = end;
    }
    Ok(&output[..written])
}

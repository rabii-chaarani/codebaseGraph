pub(super) fn join(out: &mut [u8; 512], parts: [&[u8]; 4]) -> usize {
    let mut length = 0;
    for (index, part) in parts.into_iter().enumerate() {
        if index != 0 {
            out[length] = b'|';
            length += 1;
        }
        out[length..length + part.len()].copy_from_slice(part);
        length += part.len();
    }
    length
}

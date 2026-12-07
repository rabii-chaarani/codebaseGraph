use super::digits;

pub(super) fn fraction(bytes: &[u8], offset: usize) -> Option<usize> {
    if bytes.get(offset) != Some(&b'.') {
        return Some(offset);
    }
    required_digits(bytes, offset + 1)
}

pub(super) fn exponent(bytes: &[u8], offset: usize) -> Option<usize> {
    if !matches!(bytes.get(offset), Some(b'e' | b'E')) {
        return Some(offset);
    }
    let start = offset + 1;
    let sign = usize::from(matches!(bytes.get(start), Some(b'+' | b'-')));
    required_digits(bytes, start + sign)
}

fn required_digits(bytes: &[u8], start: usize) -> Option<usize> {
    let end = digits::end(bytes, start);
    (end != start).then_some(end)
}

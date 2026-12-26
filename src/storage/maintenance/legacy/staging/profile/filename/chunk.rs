pub(super) fn split(stem: &[u8]) -> Option<(&[u8], u64)> {
    let Some(at) = stem.windows(2).rposition(|pair| pair == b"__") else {
        return Some((stem, 0));
    };
    let tail = &stem[at + 2..];
    if tail.len() < 6 || !tail.iter().all(u8::is_ascii_digit) {
        return Some((stem, 0));
    }
    Some((&stem[..at], positive_decimal(tail)?))
}

fn positive_decimal(digits: &[u8]) -> Option<u64> {
    if digits.len() > 6 && digits[0] == b'0' {
        return None;
    }
    let value = digits.iter().try_fold(0u64, |value, byte| {
        value.checked_mul(10)?.checked_add(u64::from(*byte - b'0'))
    })?;
    (value != 0).then_some(value)
}

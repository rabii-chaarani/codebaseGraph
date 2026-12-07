pub(super) fn parse(digits: &[u8]) -> Option<u128> {
    if digits.is_empty() || (digits.len() > 1 && digits[0] == b'0') {
        return None;
    }
    let mut timestamp = 0u128;
    for byte in digits {
        if !byte.is_ascii_digit() {
            return None;
        }
        timestamp = timestamp
            .checked_mul(10)?
            .checked_add(u128::from(*byte - b'0'))?;
    }
    Some(timestamp)
}

pub(super) fn valid(digits: &[u8]) -> bool {
    if digits.len() > 1 && digits[0] == b'0' {
        return false;
    }
    digits
        .iter()
        .try_fold(0u128, |n, b| {
            if b.is_ascii_digit() {
                n.checked_mul(10)?.checked_add((b - b'0') as u128)
            } else {
                None
            }
        })
        .is_some()
}

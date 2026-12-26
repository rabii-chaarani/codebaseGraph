mod digits;
mod tail;

pub(super) fn valid(bytes: &[u8]) -> bool {
    let Some(integer) = digits::integer(bytes) else {
        return false;
    };
    let Some(fraction) = tail::fraction(bytes, integer) else {
        return false;
    };
    tail::exponent(bytes, fraction) == Some(bytes.len())
}

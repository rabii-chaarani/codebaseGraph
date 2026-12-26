pub(super) fn valid(bytes: &[u8]) -> bool {
    (bytes[10] == 1 || bytes[256..352].iter().all(|byte| *byte == 0))
        && (bytes[8] != 1 || bytes[10] == 1)
        && (bytes[9] == 1 || bytes[224..240].iter().all(|byte| *byte == 0))
        && (bytes[8] != 3 || bytes[9] == 1)
}

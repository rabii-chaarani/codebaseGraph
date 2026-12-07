pub(super) fn valid(kind: u8, name_len: u8, names: &[u8; 511]) -> bool {
    let (name, padding) = names[..255].split_at(usize::from(name_len));
    if !valid_name(name, padding) || (kind == 3 && name != b"writers.fifo") {
        return false;
    }
    let (intended_len, intended_name) = names[255..].split_first().unwrap();
    if kind == 2 {
        let (intended, padding) = intended_name.split_at(usize::from(*intended_len));
        return valid_name(intended, padding);
    }
    names[255..].iter().all(|byte| *byte == 0)
}

fn valid_name(name: &[u8], padding: &[u8]) -> bool {
    !name.is_empty()
        && !matches!(name, b"." | b"..")
        && !name.iter().any(|byte| matches!(*byte, 0 | b'/' | b'\\'))
        && padding.iter().all(|byte| *byte == 0)
}

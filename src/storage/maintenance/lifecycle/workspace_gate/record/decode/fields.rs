pub(super) fn name(b: &[u8]) -> Option<[u8; 255]> {
    if b[8] != 1
        || !matches!(b[9], 1..=3)
        || b[10] == 0
        || b[11..16]
            .iter()
            .chain(&b[162..168])
            .chain(&b[423..424])
            .chain(&b[1288..])
            .any(|x| *x != 0)
    {
        return None;
    }
    let mut name = [0; 255];
    name.copy_from_slice(&b[168..423]);
    let n = b[10] as usize;
    if name[n..].iter().any(|x| *x != 0) || name[..n].iter().any(|x| matches!(*x, 0 | b'/' | b'\\'))
    {
        return None;
    }

    Some(name)
}

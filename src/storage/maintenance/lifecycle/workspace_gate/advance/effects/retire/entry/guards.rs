pub(super) fn slot(index: usize) -> Option<usize> {
    match index {
        1 => Some(0),
        2 => Some(1),
        4 => Some(2),
        _ => None,
    }
}

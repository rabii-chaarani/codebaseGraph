pub(super) fn components(value: &str) -> Option<[u32; 3]> {
    let mut fields = value.split('-');
    let date = [fields.next()?, fields.next()?, fields.next()?];
    if fields.next().is_some() || date.map(str::len) != [4, 2, 2] {
        return None;
    }
    if !date.iter().all(|s| s.bytes().all(|c| c.is_ascii_digit())) {
        return None;
    }
    let [year, month, day] = date.map(str::parse);
    match (year, month, day) {
        (Ok(year), Ok(month), Ok(day)) => Some([year, month, day]),
        _ => None,
    }
}

use super::{assignment, fields, TomlTarget};

pub(super) fn read(bytes: &[u8], target: TomlTarget) -> Result<fields::Fields, ()> {
    let text = std::str::from_utf8(bytes).map_err(|_| ())?;
    if text
        .as_bytes()
        .windows(3)
        .any(|window| window == [39, 39, 39])
        || text.contains("\"\"\"")
        || text.contains('\r')
    {
        return Err(());
    }
    let mut fields = fields::Fields::default();
    let mut offset = 0;
    for raw in text.split_inclusive('\n') {
        let line = raw.strip_suffix('\n').unwrap_or(raw);
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            super::section::enter(&mut fields, trimmed)?;
        } else if let Some((key, value, start)) = assignment(line, offset) {
            fields::set(&mut fields, target, key, value, start)?;
        }
        offset += raw.len();
    }
    Ok(fields)
}

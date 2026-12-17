use super::{assignment, fields, TomlTarget};
use crate::ci::generated::checked_text;

pub(super) fn read(bytes: &[u8], target: TomlTarget) -> Result<fields::ManifestFields, ()> {
    let text = checked_text(bytes)?;
    let mut fields = fields::ManifestFields::default();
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

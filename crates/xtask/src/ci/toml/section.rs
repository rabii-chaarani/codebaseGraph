use super::{fields::ManifestFields, parse_table};

pub(super) fn enter(fields: &mut ManifestFields, line: &str) -> Result<(), ()> {
    let parsed = parse_table(line).ok_or(())?;
    match parsed.as_str() {
        "package" => fields.package_tables += 1,
        "dependencies" => fields.dependency_tables += 1,
        "dependencies.codebase-graph" => return Err(()),
        _ => {}
    }
    fields.table = parsed;
    Ok(())
}

pub(super) fn is_bare_key(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-')
}

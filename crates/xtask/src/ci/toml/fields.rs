use super::{parse_quoted, value::parse_dependency, Span, TomlTarget};

#[derive(Default)]
pub(super) struct ManifestFields {
    pub table: String,
    pub package_tables: usize,
    pub dependency_tables: usize,
    pub name: Option<String>,
    pub version: Option<(String, Span)>,
    pub dependency: Option<(String, Span)>,
}

pub(super) fn set(
    fields: &mut ManifestFields,
    target: TomlTarget,
    key: &str,
    value: &str,
    offset: usize,
) -> Result<(), ()> {
    match (key, fields.table.as_str()) {
        ("name", "package") => unique(&mut fields.name, parse_quoted(value, offset)?.0),
        ("version", "package") => unique(&mut fields.version, parse_quoted(value, offset)?),
        ("codebase-graph", "dependencies") if matches!(target, TomlTarget::Wiki) => {
            unique(&mut fields.dependency, parse_dependency(value, offset)?)
        }
        ("codebase-graph", _) => Err(()),
        _ => Ok(()),
    }
}

fn unique<T>(slot: &mut Option<T>, value: T) -> Result<(), ()> {
    if slot.replace(value).is_some() {
        return Err(());
    }
    Ok(())
}

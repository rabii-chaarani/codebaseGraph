mod section;
use super::Span;
mod assignment;
mod fields;
mod input;
mod table;
mod value;
pub(super) use assignment::assignment;
pub(super) use table::parse_table;
pub(super) use value::parse_quoted;

#[derive(Clone, Copy)]
pub(super) enum TomlTarget {
    Package,
    Wiki,
}

pub(super) fn recognize_toml(
    bytes: &[u8],
    target: TomlTarget,
    expected_package_name: &str,
) -> Result<Vec<(String, Span)>, ()> {
    let fields = input::read(bytes, target)?;
    if fields.package_tables != 1 || fields.name.as_deref() != Some(expected_package_name) {
        return Err(());
    }
    let package = fields.version.ok_or(())?;
    match target {
        TomlTarget::Package => Ok(vec![package]),
        TomlTarget::Wiki if fields.dependency_tables == 1 => {
            Ok(vec![package, fields.dependency.ok_or(())?])
        }
        TomlTarget::Wiki => Err(()),
    }
}

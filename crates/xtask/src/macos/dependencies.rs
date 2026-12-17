mod names;
mod policy;
use super::{is_apple_system_library, load_commands::read_dependencies};
pub(super) use policy::validate;
use std::path::Path;
pub(super) type Libraries = std::collections::BTreeMap<&'static str, String>;

pub(super) fn original_openssl_dependencies(
    path: &Path,
    require_both: bool,
) -> Result<std::collections::BTreeMap<&'static str, String>, String> {
    let mut openssl = std::collections::BTreeMap::new();
    for dependency in read_dependencies(path, !require_both)? {
        if is_apple_system_library(&dependency) {
            continue;
        }
        let expected_name = names::resolve(path, &dependency)?;
        if openssl.insert(expected_name, dependency).is_some() {
            return Err(format!(
                "{} loads {expected_name} more than once",
                path.display()
            ));
        }
    }
    validate(path, require_both, &openssl)?;
    Ok(openssl)
}

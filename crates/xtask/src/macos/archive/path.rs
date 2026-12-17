use super::SOURCE_TOP;
use std::path::{Component, Path};

pub(in crate::macos) fn validate_path(path: &Path) -> Result<(), String> {
    let components: Vec<_> = path.components().collect();
    if path.is_absolute()
        || components.is_empty()
        || components[0] != Component::Normal(Path::new(SOURCE_TOP).as_os_str())
        || components
            .iter()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(format!(
            "unsafe path in verified OpenSSL archive: {}",
            path.display()
        ));
    }
    Ok(())
}

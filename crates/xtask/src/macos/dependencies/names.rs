use crate::macos::{CRYPTO_SOURCE_NAME, SSL_SOURCE_NAME};
use std::path::Path;
pub(super) fn resolve(path: &Path, dependency: &str) -> Result<&'static str, String> {
    let basename = Path::new(dependency)
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| {
            format!(
                "invalid non-system dependency {dependency:?} in {}",
                path.display()
            )
        })?;
    let expected_name = match basename {
        SSL_SOURCE_NAME => SSL_SOURCE_NAME,
        CRYPTO_SOURCE_NAME => CRYPTO_SOURCE_NAME,
        _ => {
            return Err(format!(
                "{} has unexpected non-system dependency {dependency:?}",
                path.display()
            ));
        }
    };
    Ok(expected_name)
}

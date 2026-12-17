use super::tools::{change_dependency, set_dylib_id};
use crate::macos::{dependencies::Libraries, CRYPTO_SOURCE_NAME, PAYLOAD_FILES, SSL_SOURCE_NAME};
use std::path::Path;

pub(super) fn binary(binary: &Path, dependencies: Libraries) -> Result<(), String> {
    for (name, old_path) in dependencies {
        let staged_name = if name == SSL_SOURCE_NAME {
            PAYLOAD_FILES[0]
        } else {
            PAYLOAD_FILES[1]
        };
        change_dependency(
            binary,
            &old_path,
            &format!("@executable_path/{staged_name}"),
        )?;
    }
    Ok(())
}

pub(super) fn libraries(
    ssl: &Path,
    crypto: &Path,
    ssl_dependencies: Libraries,
) -> Result<(), String> {
    change_dependency(
        ssl,
        ssl_dependencies
            .get(CRYPTO_SOURCE_NAME)
            .ok_or_else(|| "OpenSSL ssl library does not load libcrypto.3.dylib".to_string())?,
        &format!("@loader_path/{}", PAYLOAD_FILES[1]),
    )?;
    set_dylib_id(ssl, &format!("@loader_path/{}", PAYLOAD_FILES[0]))?;
    set_dylib_id(crypto, &format!("@loader_path/{}", PAYLOAD_FILES[1]))?;
    Ok(())
}

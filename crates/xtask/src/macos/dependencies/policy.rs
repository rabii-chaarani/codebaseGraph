use super::Libraries;
use crate::macos::{CRYPTO_SOURCE_NAME, PAYLOAD_FILES};
use std::path::Path;
pub(in crate::macos) fn validate(
    path: &Path,
    require_both: bool,
    openssl: &Libraries,
) -> Result<(), String> {
    if require_both {
        return executable(path, openssl);
    }
    let name = path.file_name().and_then(|name| name.to_str());
    if name == Some(PAYLOAD_FILES[0])
        && (openssl.len() != 1 || !openssl.contains_key(CRYPTO_SOURCE_NAME))
    {
        return Err(format!(
            "{} must load exactly libcrypto.3.dylib and no other non-system dependency, found {openssl:?}",
            path.display()
        ));
    }
    if name == Some(PAYLOAD_FILES[1]) && !openssl.is_empty() {
        return Err(format!(
            "{} has unexpected OpenSSL dependencies: {openssl:?}",
            path.display()
        ));
    }
    Ok(())
}

fn executable(path: &Path, openssl: &Libraries) -> Result<(), String> {
    let expected = [crate::macos::SSL_SOURCE_NAME, CRYPTO_SOURCE_NAME];
    if openssl.len() != expected.len() || !expected.iter().all(|key| openssl.contains_key(key)) {
        return Err(format!(
            "{} must load exactly one libssl.3.dylib and libcrypto.3.dylib, found {openssl:?}",
            path.display()
        ));
    }
    Ok(())
}

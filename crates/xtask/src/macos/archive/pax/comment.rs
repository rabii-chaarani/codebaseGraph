pub(super) fn validate(extension: tar::PaxExtension<'_>) -> Result<(), String> {
    let key = extension
        .key()
        .map_err(|error| format!("PAX global metadata key is not UTF-8: {error}"))?;
    let value = extension
        .value()
        .map_err(|error| format!("PAX global metadata value is not UTF-8: {error}"))?;
    if key != "comment" || value.len() != 40 || !value.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(format!(
            "unexpected OpenSSL source PAX metadata: {key}={value:?}"
        ));
    }
    Ok(())
}

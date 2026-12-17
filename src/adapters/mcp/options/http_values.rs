pub(super) fn endpoint(path: &str) -> Result<String, String> {
    if !path.starts_with('/') {
        return Err("--path must start with /".into());
    }
    Ok(path.to_string())
}
pub(super) fn token(name: &str) -> Result<String, String> {
    std::env::var(name)
        .map_err(|_| format!("Environment variable {name:?} must contain the HTTP bearer token"))
}
pub(super) fn port(value: &str) -> Result<u16, String> {
    value
        .parse()
        .map_err(|_| "--port must be between 0 and 65535".into())
}

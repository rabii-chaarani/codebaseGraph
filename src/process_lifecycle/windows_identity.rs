pub(super) fn check(name: &str) -> Result<(), String> {
    let Some(identity) = name.strip_prefix("Global\\codebase-graph-v2-") else {
        return Err("invalid inherited job context".into());
    };
    if identity.len() != 64 || !identity.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid inherited job context".into());
    }
    Ok(())
}

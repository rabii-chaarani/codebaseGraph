use super::Gate;
pub(super) fn value(gate: &mut Gate, key: &str, value: Option<String>) -> Result<(), String> {
    let value = value.ok_or_else(|| format!("{key} requires a value"))?;
    if key == "--confirm" {
        gate.confirmations.insert(value);
    } else if gate.source_sha.replace(value).is_some() {
        return Err("--source-sha may only be provided once".into());
    }
    Ok(())
}

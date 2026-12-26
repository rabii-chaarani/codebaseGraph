use super::*;
pub(super) fn managed_command(value: &Value) -> bool {
    ["command", "bash", "powershell"]
        .iter()
        .filter_map(|key| value.get(key).and_then(Value::as_str))
        .any(|command| command.contains("--managed-id") && command.contains(MANAGED_ID))
        || value
            .get("args")
            .and_then(Value::as_array)
            .is_some_and(|args| {
                args.windows(2).any(|pair| {
                    pair[0].as_str() == Some("--managed-id") && pair[1].as_str() == Some(MANAGED_ID)
                })
            })
}

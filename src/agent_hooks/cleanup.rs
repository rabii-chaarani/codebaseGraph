use super::*;
pub(super) fn remove_managed_from_event(event: &mut Value) -> bool {
    let mut changed = false;
    if let Some(hooks) = event.get_mut("hooks").and_then(Value::as_array_mut) {
        let before = hooks.len();
        hooks.retain(|hook| !managed_command(hook));
        for hook in hooks.iter_mut() {
            if let Some(nested) = hook.get_mut("hooks").and_then(Value::as_array_mut) {
                let nested_before = nested.len();
                nested.retain(|child| !managed_command(child));
                if nested.len() != nested_before {
                    changed = true;
                }
            }
        }
        hooks.retain(|hook| {
            hook.get("hooks")
                .and_then(Value::as_array)
                .is_none_or(|nested| !nested.is_empty())
        });
        changed |= hooks.len() != before;
    }
    changed
}

pub(super) fn remove_entries(entries: &mut Vec<Value>) {
    entries.retain(|entry| !managed_command(entry));
    for entry in entries.iter_mut() {
        let _ = remove_managed_from_event(entry);
    }
    entries.retain(|entry| {
        entry
            .get("hooks")
            .and_then(Value::as_array)
            .is_none_or(|children| !children.is_empty())
    });
}

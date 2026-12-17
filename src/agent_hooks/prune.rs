use super::*;
pub(super) fn prune(value: &mut Value) -> bool {
    let mut changed = false;
    if let Some(hooks) = value.get_mut("hooks").and_then(Value::as_object_mut) {
        for event in hooks.values_mut() {
            if let Some(entries) = event.as_array_mut() {
                let before = entries.len();
                entries.retain(|entry| !managed_command(entry));
                changed |= entries.len() != before;
                for entry in entries.iter_mut() {
                    changed |= remove_managed_from_event(entry);
                }
                entries.retain(|entry| {
                    entry
                        .get("hooks")
                        .and_then(Value::as_array)
                        .is_none_or(|children| !children.is_empty())
                });
            }
        }
    }
    changed
}

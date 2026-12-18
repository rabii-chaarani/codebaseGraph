use super::*;
pub(super) fn install_payload(registration: Value, hooks: Value) -> Value {
    let mut payload = registration;
    payload["agent_hooks"] = hooks;
    payload
}

use super::*;
pub(super) fn install_payload(registration: Value, daemon: Option<Value>, hooks: Value) -> Value {
    let mut payload = attach_daemon_payload(registration, daemon);
    payload["agent_hooks"] = hooks;
    payload
}

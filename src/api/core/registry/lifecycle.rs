use super::OperationHandler;
use crate::api::core::handlers::{
    handle_mcp_install, handle_refresh, handle_reinstall, handle_setup, handle_uninstall,
};
pub(super) fn handler(id: &str) -> OperationHandler {
    match id {
        "setup" => handle_setup,
        "reinstall" => handle_reinstall,
        "uninstall" => handle_uninstall,
        "mcp-install" => handle_mcp_install,
        "refresh" => handle_refresh,
        id => panic!("operation {id} does not have a handler registration"),
    }
}

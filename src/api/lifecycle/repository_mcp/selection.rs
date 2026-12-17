use super::*;
pub(super) fn clients(client: &str) -> Vec<&str> {
    if client == "all" {
        supported_mcp_clients().to_vec()
    } else {
        vec![client]
    }
}
pub(super) fn scope<'a>(client: &str, default: &'a str) -> &'a str {
    if client == "claude-project" {
        "project"
    } else {
        default
    }
}

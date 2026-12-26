use super::*;
pub(super) fn eligible(options: &McpClientInstallOptions, locality: McpTargetLocality) -> bool {
    matches!(options.install_method, McpInstallMode::Auto)
        && options.client_config_path.is_none()
        && options.legacy_server_names.is_empty()
        && locality == McpTargetLocality::Shared
}

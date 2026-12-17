use super::*;
mod results;
pub(super) fn selected(name: &str) -> Vec<String> {
    if name.trim().eq_ignore_ascii_case("all") {
        codebase_graph::api::supported_mcp_clients()
            .iter()
            .copied()
            .map(str::to_string)
            .collect::<Vec<_>>()
    } else {
        vec![name.trim().to_string()]
    }
}
pub fn install_mcp_client(request: McpInstallRequest) -> Result<serde_json::Value, String> {
    let repository_root = root::resolve(
        request
            .repo_root
            .as_deref()
            .unwrap_or_else(|| Path::new(".")),
    )?;
    let bundle_root = root::knowledge(&repository_root)?;
    let all = request.client.trim().eq_ignore_ascii_case("all");
    let mut results = Vec::new();
    let mut instruction_names = BTreeSet::new();
    for client in selected(&request.client) {
        match registration::install_single_mcp_client(
            &repository_root,
            &bundle_root,
            &request,
            &client,
        ) {
            Ok(mut result) => {
                attach_install_verification(&mut result, &request, &bundle_root);
                results::collect_name(&result, &mut instruction_names);
                results.push(result);
            }
            Err(error) if all => results.push(results::failed(&request, &client, error)),
            Err(error) => return Err(error),
        }
    }
    results::instructions(&repository_root, &request, instruction_names)?;
    results::finish(all, results)
}

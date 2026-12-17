use std::path::{Path, PathBuf};
fn sources(root: PathBuf, include_tests: bool) -> Vec<(PathBuf, String)> {
    let mut sources = Vec::new();
    let mut pending = vec![root];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if include_tests || !path.ends_with("tests") {
                    pending.push(path);
                }
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                sources.push((path, text));
            }
        }
    }
    sources
}
pub(super) fn module_source(module: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(module);
    let mut source = std::fs::read_to_string(root.with_extension("rs")).unwrap();
    if root.try_exists().unwrap() {
        for (_, text) in sources(root, false) {
            source.push('\n');
            source.push_str(&text);
        }
    }
    source
}
fn check_imports(root: PathBuf, include_tests: bool, forbidden: &[String], name: &str) {
    for (path, source) in sources(root, include_tests) {
        for dependency in forbidden {
            assert!(
                !source.contains(dependency),
                "{name} imports {dependency} in {}",
                path.display()
            );
        }
    }
}
#[test]
fn api_does_not_import_transport_adapters() {
    let api_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/api");
    let forbidden = [
        ["crate", "::adapters::cli"].concat(),
        ["crate", "::adapters::mcp"].concat(),
    ];
    check_imports(api_root, true, &forbidden, "API");
}
#[test]
fn command_and_mcp_transports_are_peer_adapters() {
    let source_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    assert!(source_root.join("adapters/cli").is_dir());
    assert!(source_root.join("adapters/mcp").is_dir());
    assert!(!source_root.join("cli").exists());

    let adapters = [
        (
            "MCP",
            source_root.join("adapters/mcp"),
            [
                ["crate", "::cli"].concat(),
                ["crate", "::adapters::cli"].concat(),
            ],
        ),
        (
            "CLI",
            source_root.join("adapters/cli"),
            [
                ["crate", "::mcp"].concat(),
                ["crate", "::adapters::mcp"].concat(),
            ],
        ),
    ];

    for (name, root, forbidden) in adapters {
        check_imports(root, false, &forbidden, name);
    }
}
#[test]
fn transport_adapters_use_only_the_public_api_facade() {
    let forbidden = [
        ["crate", "::api::contracts"].concat(),
        ["crate", "::api::materialization"].concat(),
        ["crate", "::api::normalization"].concat(),
        ["crate", "::api::refresh"].concat(),
        ["crate", "::protocol"].concat(),
        ["crate", "::db_writer"].concat(),
        ["crate", "::execution"].concat(),
        ["crate", "::scan"].concat(),
        ["crate", "::staging_writer"].concat(),
    ];
    let adapters_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/adapters");
    check_imports(adapters_root, false, &forbidden, "transport adapter");
    for source in [
        module_source("src/adapters/cli/dispatch"),
        module_source("src/adapters/cli/setup"),
        module_source("src/adapters/cli/reinstall"),
        module_source("src/adapters/cli/uninstall"),
        module_source("src/adapters/cli/install/command"),
        module_source("src/adapters/cli/install/verify"),
        module_source("src/adapters/cli/materialization/command"),
        module_source("src/adapters/cli/watch/command"),
        module_source("src/adapters/mcp/refresh"),
        module_source("src/adapters/mcp/tools"),
    ] {
        assert!(
            source.contains("CodebaseGraphApi"),
            "product-facing adapter does not use CodebaseGraphApi"
        );
    }
}
#[test]
fn command_subadapters_do_not_import_sibling_behavior() {
    let adapters = [
        (
            "watch",
            [
                module_source("src/adapters/cli/watch/command"),
                module_source("src/adapters/cli/watch/options"),
            ],
            ["materialization::", "materialization::{"],
        ),
        (
            "materialization",
            [
                module_source("src/adapters/cli/materialization/command"),
                module_source("src/adapters/cli/materialization/mod"),
            ],
            ["watch::", "watch::{"],
        ),
    ];

    for (name, sources, forbidden) in adapters {
        for source in sources {
            for dependency in forbidden {
                assert!(
                    !source.contains(dependency),
                    "{name} adapter imports sibling behavior through {dependency}"
                );
            }
        }
    }
}

#[test]
fn transport_adapters_do_not_import_product_execution_services() {
    let adapters = [
        ("CLI dispatch", module_source("src/adapters/cli/dispatch")),
        (
            "CLI materialization",
            module_source("src/adapters/cli/materialization/command"),
        ),
        ("MCP tools", module_source("src/adapters/mcp/tools")),
        (
            "watch command",
            module_source("src/adapters/cli/watch/command"),
        ),
        ("MCP refresh", module_source("src/adapters/mcp/refresh")),
    ];
    let forbidden = [
        ["crate", "::db_writer"].concat(),
        ["crate", "::scan"].concat(),
        ["crate", "::execution"].concat(),
        ["crate", "::staging_writer"].concat(),
        ["crate", "::adapters::cli::graph"].concat(),
        ["crate", "::adapters::cli::materialization"].concat(),
        ["materialize", "_syntax_batch"].concat(),
        ["execute", "_materialization_pipeline"].concat(),
        ["execute", "_graph_search"].concat(),
        ["execute", "_read_only_query"].concat(),
        ["execute", "_refresh_operation"].concat(),
        ["start", "_native_watcher"].concat(),
        ["run", "_poll_watch"].concat(),
        ["resolve", "_source_root"].concat(),
        ["write", "_database("].concat(),
    ];

    for (name, source) in adapters {
        for dependency in &forbidden {
            assert!(
                !source.contains(dependency),
                "{name} bypasses the Public API Facade through {dependency}"
            );
        }
    }
}
#[test]
fn mcp_tools_leave_product_request_and_refresh_policy_in_the_api() {
    let source = module_source("src/adapters/mcp/tools");
    let forbidden = [
        "SearchRequest",
        "ContextRequest",
        "QueryRequest",
        ".read_guard()",
        "\"graph_search\" =>",
        "unwrap_or(\"brief\")",
        "unwrap_or(\"standard\")",
    ];

    for policy in forbidden {
        assert!(
            !source.contains(policy),
            "MCP tools contain API-owned product policy: {policy}"
        );
    }
    assert!(source.contains("execute_invocation"));
    assert!(source.contains("resolve_mcp_operation"));
    assert!(!source.contains("mcp_tool_name == Some(tool_name)"));
}

#[test]
fn only_graph_writer_submits_database_updates() {
    let graph_writer = module_source("src/staging_writer/writer");
    assert!(graph_writer.contains(&["write", "_database_with_metrics("].concat()));

    let other_materialization_modules = [
        module_source("src/execution/run"),
        module_source("src/execution/plan"),
        module_source("src/execution/parallel"),
        module_source("src/adapters/cli/materialization/command"),
        module_source("src/api/materialization"),
    ];
    for source in other_materialization_modules {
        assert!(!source.contains(&["write", "_database_with_metrics("].concat()));
    }
}
#[test]
fn single_file_modules_are_checked_without_a_subdirectory() {
    let source = module_source("src/adapters/mcp/refresh");
    assert!(source.contains("start_configured_api"));
}

use crate::adapters::cli::format::metadata::metadata_help;
use crate::adapters::{
    cli::{
        format::graph::{graph_health_help, graph_query_help, graph_search_help},
        util::parse_usize_arg,
    },
    required_arg,
};
use std::path::PathBuf;
mod paths;
#[derive(Default)]
struct Paths {
    root: Option<PathBuf>,
    config: Option<PathBuf>,
    db: Option<PathBuf>,
    manifest: Option<PathBuf>,
}

mod health;
mod query;
mod query_args;
mod query_output;
mod query_values;

#[derive(Debug, Default)]
pub(crate) struct HealthOptions {
    pub(crate) confirm_legacy_quiescence: bool,
    pub(crate) repo_root: Option<PathBuf>,
    pub(crate) config: Option<PathBuf>,
    pub(crate) db: Option<PathBuf>,
    pub(crate) manifest: Option<PathBuf>,
    pub(crate) help: bool,
    pub(crate) json: bool,
}

#[derive(Debug, Default)]
pub(crate) struct GraphQueryOptions {
    pub(crate) statement: String,
    pub(crate) parameters: serde_json::Map<String, serde_json::Value>,
    pub(crate) limit: usize,
    pub(crate) repo_root: Option<PathBuf>,
    pub(crate) config: Option<PathBuf>,
    pub(crate) db: Option<PathBuf>,
    pub(crate) manifest: Option<PathBuf>,
    pub(crate) help: bool,
    pub(crate) json: bool,
}

#[derive(Debug)]
pub(crate) struct MetadataOutputOptions {
    pub(crate) format: String,
    pub(crate) pretty: bool,
    pub(crate) help: bool,
}

mod architecture;
mod metadata;
mod output;
mod syntax;
#[derive(Debug)]
pub(crate) struct ArchitectureQueryOptions {
    pub(in crate::adapters::cli) output: MetadataOutputOptions,
    pub(in crate::adapters::cli) group: Option<String>,
}

#[derive(Debug)]
pub(crate) struct SyntaxCatalogOptions {
    pub(in crate::adapters::cli) language: String,
    pub(in crate::adapters::cli) output: MetadataOutputOptions,
}

#[derive(Debug)]
pub(crate) struct GraphSearchOptions {
    pub(crate) query: String,
    pub(crate) layer: String,
    pub(crate) limit: usize,
    pub(crate) profile: String,
    pub(crate) budget: usize,
    pub(crate) context_limit: usize,
    pub(crate) max_depth: Option<usize>,
    pub(crate) detail: String,
    pub(crate) repo_root: Option<PathBuf>,
    pub(crate) config: Option<PathBuf>,
    pub(crate) db: Option<PathBuf>,
    pub(crate) manifest: Option<PathBuf>,
    pub(crate) output: MetadataOutputOptions,
}

mod compatibility;
mod context;
mod search;
mod search_limits;
mod search_output;
mod search_paths;
mod search_values;
#[derive(Debug)]
pub(crate) struct GraphContextOptions {
    pub(in crate::adapters::cli) search: GraphSearchOptions,
    pub(in crate::adapters::cli) node_id: Option<String>,
    pub(in crate::adapters::cli) node_type: Option<String>,
}

#[cfg(test)]
mod maintenance_tests {
    use super::HealthOptions;

    #[test]
    fn health_quiescence_confirmation_is_opt_in_and_documented() {
        assert!(!HealthOptions::parse(&[]).unwrap().confirm_legacy_quiescence);
        let arguments = vec!["--confirm-legacy-quiescence".into(), "--json".into()];
        let options = HealthOptions::parse(&arguments).unwrap();
        assert!(options.confirm_legacy_quiescence);
        assert!(options.json);
        let help = crate::adapters::cli::format::graph::graph_health_help();
        assert!(help.contains("--confirm-legacy-quiescence"));
        assert!(help.contains("stopped and upgraded"));
        assert!(HealthOptions::parse(&["--confirm-legacy-quiescence=true".into()]).is_err());
    }
}
#[cfg(test)]
#[test]
fn source_alias_uses_root_error() {
    let args = vec!["--source-root".to_owned()];
    let mut paths = Paths::default();
    assert_eq!(
        paths.consume(&args, 0).unwrap_err(),
        "--repo-root requires a path"
    );
}
#[cfg(test)]
#[test]
fn syntax_format_override_is_ordered() {
    let mut output = MetadataOutputOptions::block();
    let args = vec!["--json".into(), "--format".into(), "block".into()];
    assert_eq!(output.consume(&args, 0).unwrap(), Some(1));
    assert_eq!(output.consume(&args, 1).unwrap(), Some(2));
    assert_eq!(output.format, "block");
}
#[cfg(test)]
#[test]
fn search_output_flags_retain_their_immediate_values() {
    let mut flags = Vec::new();
    let args = vec!["--format".to_owned(), "--json".to_owned()];
    assert_eq!(search_output::collect(&args, 0, &mut flags), Some(2));
    assert_eq!(flags, args);
}

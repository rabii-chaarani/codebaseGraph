mod options;
use super::*;
use crate::api::lifecycle::Migration;
pub(super) fn run(args: &[String], stdout: &mut impl Write) -> Result<(), String> {
    if matches!(args.first().map(String::as_str), Some("--help" | "-h")) {
        return writeln!(stdout,"codebase-graph mcp migrate [--repo-root PATH] [--client-config CLIENT PATH] [--dry-run] [--json]").map_err(|e|e.to_string());
    }
    let migration = options::parse(args)?;

    let report = migration.run(crate::adapters::cli::install::verify_migration)?;
    writeln!(stdout, "{report:#}").map_err(|e| e.to_string())
}

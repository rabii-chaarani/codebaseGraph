mod internal;
mod mcp;
mod worker;
use crate::adapters::cli::run;
use std::{env, io};
pub fn run_from_env() -> Result<(), String> {
    if let Ok(executable) = env::current_exe() {
        crate::db_writer::register_phase_worker_executable(executable.clone());
        crate::materialization_worker::register_worker_executable(executable);
    }
    let args: Vec<String> = env::args().skip(1).collect();
    run_process_args(args)
}

pub(crate) fn run_process_args(args: Vec<String>) -> Result<(), String> {
    if args.first().map(String::as_str) == Some("__codebase_graph_internal") {
        return internal::run(&args[1..]);
    }
    if args.first().map(String::as_str) == Some("mcp") {
        if let Some(result) = mcp::serve(&args) {
            return result;
        }
    }
    run(args, &mut io::stdout())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal_materialization_worker_mode_is_selected_before_public_commands() {
        let error = run_process_args(vec![
            "__codebase_graph_internal".to_string(),
            "materialization-worker-v1".to_string(),
        ])
        .unwrap_err();
        assert_eq!(
            error,
            "internal protocol v1 is unsupported; restart the codebaseGraph daemon and helpers together"
        );
    }
    #[test]
    fn internal_dispatch_preserves_missing_and_unknown_command_errors() {
        assert_eq!(internal::run(&[]).unwrap_err(), "missing internal command");
        assert_eq!(
            internal::run(&["other".into()]).unwrap_err(),
            "unknown internal command: other"
        );
    }
}

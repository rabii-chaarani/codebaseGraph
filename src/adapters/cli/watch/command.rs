mod config;
mod observer;
use super::{
    options::{WatchBackend, WatchOptions},
    output::{write_watch_event, write_watch_status},
};
use crate::adapters::cli::{format::watch_help, materialization_input::materialize_request};
use crate::api::{
    CodebaseGraphApi, OutputFormat, RefreshBackend, RefreshLoopConfig, RefreshWatchConfig,
    RefreshWatchObserver, RefreshWatchSummary,
};
use std::{io::Write, time::Duration};

pub(in crate::adapters::cli) fn run_watch<W: Write>(
    args: &[String],
    stdout: &mut W,
) -> Result<(), String> {
    let options = WatchOptions::parse(args)?;
    if options.help {
        writeln!(stdout, "{}", watch_help()).map_err(|error| error.to_string())?;
        return Ok(());
    }
    let config = config::build(&options);
    let request = materialize_request(&options.materialize, OutputFormat::Typed);
    CodebaseGraphApi::new()
        .watch_repository(&request, config, &mut CliRefreshObserver { stdout })
        .map_err(|error| error.message)
}

struct CliRefreshObserver<'a, W> {
    stdout: &'a mut W,
}

fn error_reason(error: &str) -> String {
    let reason = error.lines().next().unwrap_or("refresh_failed").trim();
    if reason.is_empty() {
        "refresh_failed".to_string()
    } else {
        reason
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("_")
            .chars()
            .take(160)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::error_reason;

    #[test]
    fn watch_error_reason_compacts_multiline_errors() {
        assert_eq!(
            error_reason("IO exception: Could not set lock\nSee docs"),
            "IO_exception:_Could_not_set_lock"
        );
    }
}

use super::{http::HttpServeOptions, install::McpInstallRequest, TransportError, TransportPayload};
use std::{io::Write, path::PathBuf};

const HELP_TEXT: &str = "\
k-wiki

USAGE:
  k-wiki validate <bundle> [--profile consume|conformant|recommended] [--json]
  k-wiki install [--repo-root <directory>]
  k-wiki build <bundle> --out <directory> [--base-url <path>]
  k-wiki serve <bundle> [--host 127.0.0.1] [--port 4321]
  k-wiki inspect <bundle> --concept <concept-id>
  k-wiki check-links <bundle> [--include-external]
  k-wiki mcp install --client <client> [--repo-root <directory>] [--scope local|user|project] [--name <name>] [--client-config-path <path>] [--dry-run] [--verify]
  k-wiki mcp [bundle]
  k-wiki --version
";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidationProfile {
    Consume,
    Conformant,
    Recommended,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CliRequest {
    Install {
        repo_root: Option<PathBuf>,
    },
    InstallMcp {
        request: McpInstallRequest,
    },
    Validate {
        bundle: PathBuf,
        profile: ValidationProfile,
        json: bool,
    },
    Build {
        bundle: PathBuf,
        out: PathBuf,
        base_url: Option<String>,
    },
    Serve {
        bundle: PathBuf,
        options: HttpServeOptions,
    },
    Inspect {
        bundle: PathBuf,
        concept_id: String,
    },
    CheckLinks {
        bundle: PathBuf,
        include_external: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CliAction {
    Help,
    Version,
    Request(CliRequest),
}

pub fn help_text() -> &'static str {
    HELP_TEXT
}

mod build;
mod commands;
mod inspect;
mod install;
mod links;
mod local;
mod options;
mod output;
mod validate;
pub fn parse_args(args: &[String]) -> Result<CliAction, String> {
    match args.first().map(String::as_str) {
        None | Some("-h" | "--help" | "help") => Ok(CliAction::Help),
        Some("-V" | "--version") if args.len() == 1 => Ok(CliAction::Version),
        Some(command) => commands::parse_command(command, args),
    }
}

use options::{required_path, required_value};
pub use output::run;

#[cfg(test)]
mod tests;

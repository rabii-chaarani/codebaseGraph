use std::{
    io::{self, BufRead, Write},
    net::SocketAddr,
    path::{Path, PathBuf},
};

use k_wiki::{
    adapters::{
        cli::{self, CliRequest},
        http, install, mcp, TransportError, TransportPayload,
    },
    api::*,
    authoring::*,
    bundle::load_bundle,
    diagnostic::DiagnosticSeverity,
    service::LocalWikiService,
};

#[path = "commands/dispatch.rs"]
mod dispatch;
use dispatch::*;
#[path = "commands/installation.rs"]
mod installation;
use installation::*;
#[path = "commands/operations.rs"]
mod operations;
use operations::*;
#[path = "commands/validation.rs"]
mod validation;
use validation::*;
#[path = "commands/summary.rs"]
mod summary;
use summary::*;
#[path = "commands/profile.rs"]
mod profile;
use profile::*;
#[path = "commands/preview.rs"]
mod preview;
use preview::*;
#[path = "commands/address.rs"]
mod address;
use address::*;
#[path = "commands/client.rs"]
mod client;
use client::*;
#[path = "commands/errors.rs"]
mod errors;
use errors::*;
#[path = "commands/authoring.rs"]
mod authoring;
use authoring::*;
#[path = "commands/stdio.rs"]
mod stdio;
use stdio::*;
#[path = "commands/rpc.rs"]
mod rpc;
use rpc::*;
#[path = "commands/startup.rs"]
mod startup;
use startup::*;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|argument| argument == "mcp")
        && args.get(1).is_none_or(|argument| argument != "install")
    {
        run_mcp(&args);
        return;
    }

    let mut stdout = io::stdout();
    let mut stderr = io::stderr();

    let exit_code = match cli::run(&args, &mut stdout, &mut stderr, dispatch_cli) {
        Ok(code) => code,
        Err(error) => {
            let _ = writeln!(stderr, "{error}");
            2
        }
    };

    std::process::exit(exit_code);
}
#[cfg(test)]
#[path = "commands/tests/mod.rs"]
mod tests;

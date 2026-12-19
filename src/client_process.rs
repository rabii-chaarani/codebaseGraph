pub(crate) use discovery::discover;
#[cfg(windows)]
mod batch;
mod discovery;
mod launch;
mod pin;
#[cfg(not(windows))]
mod platform;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use batch::validate_batch_script_path;
use pin::absolute_path;
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;
#[cfg(windows)]
use windows as platform;

/// A client executable selected from a pinned path rather than a name that
/// `Command` would have to search again at spawn time.
#[derive(Debug)]
pub(crate) struct ClientExecutable {
    path: PathBuf,
    #[cfg(windows)]
    kind: ExecutableKind,
}

#[cfg(windows)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ExecutableKind {
    Direct,
    Batch,
}

impl ClientExecutable {
    /// Build a structured command using the already selected path.
    ///
    /// Arguments remain separate throughout native and batch execution. The
    /// standard library's Windows batch handling is deliberately used for
    /// `.cmd` and `.bat` files; this module does not construct shell command
    /// strings or use raw arguments.
    pub(crate) fn command(&self, args: &[String]) -> Result<Command, String> {
        launch::command(self, args)
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod mcp_client_fixture_compile {
    include!("../tests/support/mcp_client_fixture.rs");

    const _: fn() = main;
}

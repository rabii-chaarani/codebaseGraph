use crate::error::NativeError;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::controls::terminal_invalid;

mod apply;
mod frame;
mod lease;
mod prepare;
mod prepared;
mod proofs;

pub(crate) use apply::with_terminal_workspace;
pub(crate) use lease::TerminalWorkspaceLease;
#[cfg(test)]
pub(crate) use prepare::prepare_terminal_workspace;
pub(crate) use prepare::prepare_terminal_workspace_boxed;
pub(crate) use prepared::PreparedTerminalWorkspace;
pub(crate) use proofs::WorkspaceRemovalScope;

fn trace(_stage: &str, _error: &FixedControlError) {
    #[cfg(test)]
    if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
        eprintln!("cleanup terminal preparation {_stage}: {_error:?}");
    }
}

fn invalid(stage: &str) -> FixedControlError {
    let error = terminal_invalid();
    trace(stage, &error);
    error
}

fn terminal_io(error: NativeError) -> FixedControlError {
    match error {
        NativeError::Io(error) => error.into(),
        _ => terminal_invalid(),
    }
}

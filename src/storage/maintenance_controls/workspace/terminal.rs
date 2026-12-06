use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_controls::terminal_invalid;

mod apply;
mod prepare;

pub(crate) use apply::with_terminal_workspace;
pub(crate) use prepare::prepare_terminal_workspace_boxed;

fn trace(_stage: &str, _error: &FixedControlError) {
    #[cfg(test)]
    super::super::trace_terminal_preparation(_stage, _error);
}

fn invalid(stage: &str) -> FixedControlError {
    let error = terminal_invalid();
    trace(stage, &error);
    error
}

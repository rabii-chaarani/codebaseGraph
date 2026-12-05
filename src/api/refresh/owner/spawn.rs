use super::{RefreshExitFinalizer, RefreshRuntime, RefreshTerminal};
use crate::api::refresh::state::RefreshState;
use crate::api::refresh::supervisor::RefreshServiceExit;
use serde_json::json;
use std::sync::Arc;
use std::thread;

pub(super) fn spawn_refresh_task<F>(state: Arc<RefreshState>, run: F) -> RefreshRuntime
where
    F: FnOnce(&Arc<RefreshState>) -> Result<RefreshServiceExit, String> + Send + 'static,
{
    let thread_state = Arc::clone(&state);
    let spawned = spawn_refresh_thread(move || supervise_task(&thread_state, run));
    match spawned {
        Ok(thread) => RefreshRuntime {
            state,
            thread: Some(thread),
        },
        Err(error) => {
            state.set_error(
                "failed",
                format!("failed to start refresh supervisor: {error}"),
            );
            RefreshRuntime {
                state,
                thread: None,
            }
        }
    }
}

pub(super) fn supervise_task<F>(state: &Arc<RefreshState>, run: F)
where
    F: FnOnce(&Arc<RefreshState>) -> Result<RefreshServiceExit, String>,
{
    let mut exit = RefreshExitFinalizer {
        state,
        terminal: None,
    };
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(state))) {
        Ok(Ok(RefreshServiceExit::StoppedAfterDrain)) => {
            exit.terminal = Some(RefreshTerminal::Stopped)
        }
        Ok(Ok(RefreshServiceExit::LegacyDisabled(reason))) => {
            exit.terminal = Some(RefreshTerminal::Disabled(reason));
        }
        Ok(Err(error)) => {
            eprintln!(
                "{}",
                json!({"event":"repository.refresh_error", "message":&error})
            );
            exit.terminal = Some(RefreshTerminal::Failed(error));
        }
        Err(payload) => {
            exit.terminal = Some(RefreshTerminal::Failed(
                "refresh supervisor panicked; retry requires service restart".into(),
            ));
            drop(payload);
        }
    }
}

pub(super) fn spawn_refresh_thread<F: FnOnce() + Send + 'static>(
    body: F,
) -> std::io::Result<thread::JoinHandle<()>> {
    #[cfg(test)]
    if super::INJECT_REFRESH_SPAWN_FAILURE.with(|flag| flag.replace(false)) {
        drop(body);
        return Err(std::io::Error::other("fixture refresh spawn failure"));
    }
    thread::Builder::new()
        .name("codebase-graph-refresh".into())
        .spawn(body)
}

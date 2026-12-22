// Route early advisories via the existing bounded progress pipe in isolated
// workers. In-process callers must never write frames to the host's stdout.
use super::{emit_progress, WorkerProgressFrame, WORKER_PROTOCOL_VERSION};
mod scope;
pub(super) use scope::with_build;
use std::io::Write;

const PHASE: &str = "rebuild_disk_advisory";
pub(crate) fn report(message: &str) {
    scope::BUILD.with_borrow(|id| match id {
        Some(id) => {
            let _ = emit_progress(&WorkerProgressFrame {
                version: WORKER_PROTOCOL_VERSION,
                build_id: id.clone(),
                phase: PHASE.into(),
                current: 0,
                total: 1,
                path: Some(message.to_owned()),
            });
        }
        None => write(message),
    });
}

fn write(message: &str) {
    let _ = writeln!(std::io::stderr().lock(), "{message}");
}
pub(super) fn forward(frame: &WorkerProgressFrame) {
    if frame.phase == PHASE {
        if let Some(message) = frame.path.as_deref().filter(|s| is_diagnostic(s)) {
            write(message);
        }
    }
}

mod message;
pub(super) use message::is_diagnostic;

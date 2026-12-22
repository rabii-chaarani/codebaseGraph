use super::*;
pub(super) fn isolated_phase_error(
    request: &LadybugWritePhaseRequest,
    status: &str,
    child_error: &str,
) -> String {
    let db_path = request.db_path.display().to_string();
    let db_path = truncate_utf8_head(&db_path, 1024);
    let status = truncate_utf8_head(status, 1024);

    let (phase, target) = description(&request.phase);
    let context = format!(
        "isolated Ladybug write phase exited with {status}: phase={phase} db={db_path} max_num_threads={}{target}; ",
        request.max_num_threads,
    );
    let marker = "[stderr truncated] ";
    let payload = child_error.strip_prefix(marker).unwrap_or(child_error);
    let truncated = child_error.starts_with(marker)
        || payload.len() > MAX_CHILD_ERROR_BYTES.saturating_sub(context.len());
    let budget = MAX_CHILD_ERROR_BYTES
        .saturating_sub(context.len())
        .saturating_sub(if truncated { marker.len() } else { 0 });
    let tail = truncate_utf8_tail(payload, budget);
    if truncated {
        format!("{context}{marker}{tail}")
    } else {
        format!("{context}{tail}")
    }
}

fn description(phase: &LadybugWritePhase) -> (&'static str, String) {
    match phase {
        LadybugWritePhase::Schema { .. } => ("schema", String::new()),
        LadybugWritePhase::Copy {
            index,
            total,
            statement,
            ..
        } => (
            "copy",
            format!(
                " copy={}/{} target={}",
                index.saturating_add(1),
                total,
                truncate_utf8_head(copy_target(statement), 1024)
            ),
        ),
        LadybugWritePhase::Index { table } | LadybugWritePhase::ArtIndex { table } => (
            "index",
            format!(" target={}", truncate_utf8_head(table, 1024)),
        ),
        LadybugWritePhase::PostCopy { .. } => ("post-copy", String::new()),
    }
}

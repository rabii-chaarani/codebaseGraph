use super::*;
pub(super) fn enter(
    job: &ExecutionJob,
) -> Option<Option<crate::api::graph_read::session::watch::Guard>> {
    Some(if crate::api::graph_read::session::coordinated() {
        if matches!(job.stream.peek(&mut [0]), Ok(0)) {
            return None;
        }
        Some(crate::api::graph_read::session::watch::install(
            job.context.deadline,
            job.stream.try_clone().ok()?,
        ))
    } else {
        None
    })
}

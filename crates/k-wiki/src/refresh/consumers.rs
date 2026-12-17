use super::*;
pub(super) fn dispatch_graph(
    consumer: &mut (impl GraphRefreshConsumer + ?Sized),
    paths: &[String],
) -> ConsumerRefreshStatus {
    if paths.is_empty() {
        return ConsumerRefreshStatus::Skipped;
    }
    match consumer.refresh_graph(paths) {
        Ok(()) => ConsumerRefreshStatus::Succeeded,
        Err(failure) => ConsumerRefreshStatus::Failed {
            code: failure.code,
            retryable: failure.retryable,
        },
    }
}

pub(super) fn dispatch_wiki(
    consumer: &mut (impl WikiRefreshConsumer + ?Sized),
    changes: &[RepositoryChange],
) -> ConsumerRefreshStatus {
    if changes.is_empty() {
        return ConsumerRefreshStatus::Skipped;
    }
    match consumer.refresh_wiki(changes) {
        Ok(()) => ConsumerRefreshStatus::Succeeded,
        Err(failure) => ConsumerRefreshStatus::Failed {
            code: failure.code,
            retryable: failure.retryable,
        },
    }
}

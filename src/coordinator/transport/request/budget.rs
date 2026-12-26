use super::*;
pub(super) fn deadlines(
    context: ExecutionContext,
) -> Result<(Option<u64>, Option<Instant>), ApiError> {
    let timeout_ms = context
        .remaining()?
        .map(|remaining| remaining.as_nanos().saturating_add(999_999) / 1_000_000)
        .map(|millis| {
            millis.clamp(
                1,
                u128::from(if context.extended {
                    120000
                } else {
                    MAX_DEADLINE_MILLIS
                }),
            ) as u64
        });
    let coordinator_deadline =
        timeout_ms.map(|timeout| Instant::now() + Duration::from_millis(timeout));
    let execution_deadline = context
        .deadline
        .into_iter()
        .chain(coordinator_deadline)
        .min();
    Ok((timeout_ms, execution_deadline))
}

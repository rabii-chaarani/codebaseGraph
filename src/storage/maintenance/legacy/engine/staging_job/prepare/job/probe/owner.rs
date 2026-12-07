use super::super::super::super::errors::staging_trace;
use super::super::{bind::Observed, source, FixedControlError, MemoryBox, Request};
use std::path::Path;

#[inline(never)]
pub(in crate::storage::maintenance::legacy::engine::staging_job::prepare::job) fn source(
    request: &Request<'_>,
    path: &Path,
    cohort: &source::AcceptedLegacyRootCohort,
) -> Result<Observed, FixedControlError> {
    let memory = request.memory;
    let mut scope =
        boxed_scope(request, path).map_err(|error| staging_trace("scope preparation", error))?;
    scope
        .prepare_enrollment_in_cohort(cohort, memory)
        .map_err(|error| staging_trace("cohort enrollment preparation", error))?;
    let actual = source::observe_legacy_staging_source_version(&mut scope, memory)
        .map_err(|error| staging_trace("source version observation", error))?;
    let owner = match actual {
        Some(_) if scope.publication_recovery_pending() => None,
        Some(actual) => Some(
            source::reopen_legacy_staging_owner(&mut scope, &actual, memory)
                .map_err(|error| staging_trace("owner reopen", error))?,
        ),
        None => None,
    };
    Ok(Observed {
        scope,
        owner,
        actual,
    })
}

#[inline(never)]
fn boxed_scope(
    request: &Request<'_>,
    path: &Path,
) -> Result<MemoryBox<source::PreparedLegacyStagingScope>, FixedControlError> {
    source::prepare_legacy_staging_scope_boxed(
        request.target,
        request.binding,
        path,
        request.memory,
    )
}

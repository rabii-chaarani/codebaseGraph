use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;
use crate::storage::maintenance::lifecycle::generations::discovery::feed::CandidateSink;
use crate::storage::maintenance::lifecycle::generations::discovery::scan::failure::WalkError;
use crate::storage::maintenance::lifecycle::generations::discovery::scan::walk::counts::Counts;

mod candidate;
mod disposition;
mod name;
mod visit;

// A metadata observation carries no mutation authority.
#[allow(clippy::too_many_arguments)]
pub(super) fn observe(
    generations: &RootedDirectory,
    managed: FileIdentity,
    current: (&[u8; 128], u8),
    scope: RootOriginBinding,
    name: &[u8],
    cancel: &dyn Fn() -> bool,
    emit: &mut CandidateSink<'_>,
    report: &mut Counts,
) -> std::io::Result<Option<WalkError>> {
    if cancel() {
        return Ok(Some(WalkError::Cancelled));
    }
    report.inspect()?;
    let Some(candidate) = candidate::select(name, current, report) else {
        return Ok(None);
    };
    let observation = visit::closed(
        generations,
        managed,
        scope,
        name,
        &candidate.generation,
        candidate.id,
        report,
        emit,
    );
    Ok(disposition::record(report, observation))
}

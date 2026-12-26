use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;
use crate::storage::maintenance::lifecycle::generations::discovery::scan::walk::counts::Counts;
use {
    crate::storage::maintenance::lifecycle::generations::discovery::feed::publish,
    crate::storage::maintenance::lifecycle::generations::discovery::feed::CandidateFailure,
    crate::storage::maintenance::lifecycle::generations::discovery::feed::CandidateSink,
};

mod children;
mod receipts;

#[allow(clippy::too_many_arguments)]
pub(super) fn closed(
    generations: &RootedDirectory,
    managed: FileIdentity,
    scope: RootOriginBinding,
    name: &[u8],
    generation: &[u8; 128],
    id: &[u8],
    report: &mut Counts,
    emit: &mut CandidateSink<'_>,
) -> Result<(), CandidateFailure> {
    let directory = generations
        .open_directory_readonly(name)
        .map_err(|_| CandidateFailure::Unavailable)?;
    receipts::verify(&directory, managed, scope, generation, id.len())
        .ok_or(CandidateFailure::Unavailable)?;
    children::inspect(
        &directory,
        &mut report.unknown,
        &mut report.category_complete,
    )
    .map_err(|_| CandidateFailure::Unavailable)?;
    report.final_generations = report.final_generations.saturating_add(1);
    publish(emit, id)
}

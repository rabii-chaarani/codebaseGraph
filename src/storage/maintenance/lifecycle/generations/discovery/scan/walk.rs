use super::failure::WalkError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;
use crate::storage::maintenance::lifecycle::generations::discovery::feed::CandidateSink;
use counts::Counts;

pub(super) mod counts;
mod entry;

pub(super) fn discover(
    generations: &RootedDirectory,
    managed: FileIdentity,
    current: (&[u8; 128], u8),
    scope: RootOriginBinding,
    cancel: &dyn Fn() -> bool,
    emit: &mut CandidateSink<'_>,
) -> Result<Counts, WalkError> {
    let mut report = Counts::empty();
    let mut names = [0; 4096];
    let mut failure = None;
    let visited = generations.visit_entries(&mut names, &mut |name| match entry::observe(
        generations,
        managed,
        current,
        scope,
        name,
        cancel,
        emit,
        &mut report,
    )? {
        Some(error) => {
            failure = Some(error);
            Err(std::io::ErrorKind::Interrupted.into())
        }
        None => Ok(()),
    });
    complete(visited, failure)?;
    Ok(report)
}

fn complete(visited: std::io::Result<()>, failure: Option<WalkError>) -> Result<(), WalkError> {
    if let Some(error) = failure {
        return Err(error);
    }
    Ok(visited?)
}

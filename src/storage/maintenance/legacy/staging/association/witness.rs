mod build;
mod emit;
pub(super) mod keys;
mod replay;
mod resolve;
mod seeds;
mod value;

use super::super::{ReplayStagingCertificates, ReplaySummary, RootedDirectory};

pub(in crate::storage::maintenance::legacy::staging::association) struct StagingWitnesses<
    'a,
    R: ReplayStagingCertificates + ?Sized,
> {
    root: &'a RootedDirectory,
    replay: &'a R,
    context: [u8; 32],
    summary: ReplaySummary,
    cancel: &'a dyn Fn() -> bool,
    repository: &'a [u8],
    label: &'a [u8],
    repo_id: ([u8; 64], usize),
    root_id: ([u8; 64], usize),
    contains_id: ([u8; 64], usize),
}

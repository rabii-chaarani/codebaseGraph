mod admission;
mod evidence;
mod references;

pub(super) use admission::admission;
pub(super) use evidence::{absent, evidence, io};
pub(super) use references::reference;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CandidateError {
    ResourceLimit,
    Io(std::io::ErrorKind),
    Stale,
    InvalidEvidence,
    Cancelled,
}

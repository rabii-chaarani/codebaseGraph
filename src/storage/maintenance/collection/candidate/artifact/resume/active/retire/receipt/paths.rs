use super::{absent, io, CandidateError};
use std::fs::File;

pub(super) fn both_absent(
    public: std::io::Result<File>,
    private: std::io::Result<File>,
) -> Result<bool, CandidateError> {
    match (public, private) {
        (Err(a), Err(b)) if absent(&a) && absent(&b) => Ok(true),
        (Err(error), _) if !absent(&error) => Err(io(error)),
        (_, Err(error)) if !absent(&error) => Err(io(error)),
        _ => Ok(false),
    }
}

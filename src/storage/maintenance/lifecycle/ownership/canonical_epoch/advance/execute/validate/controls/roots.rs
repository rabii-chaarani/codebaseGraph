use crate::storage::locks::{
    FixedControlError as Error, FixedControlKind as Kind, FixedControlProblem as Problem,
};

use super::super::{CanonicalEpochFrame, EpochIo};
use super::pins::verify;

pub(in crate::storage::maintenance::lifecycle::ownership::canonical_epoch::advance::execute) fn verify_roots(
    frame: &CanonicalEpochFrame<'_>,
    io: &mut EpochIo<'_>,
) -> Result<(), Error> {
    let expected = &frame.expected.record;
    for (path, identity) in [
        (frame.paths.root, expected.root),
        (frame.paths.destination, expected.scope.destination),
    ] {
        verify(path, Kind::Directory, identity, io)?;
    }
    for (path, identity) in frame
        .paths
        .reference_roots
        .iter()
        .zip(expected.scope.reference_roots)
    {
        match (path, identity) {
            (Some(path), Some(identity)) => {
                verify(path, Kind::Directory, identity, io)?;
            }
            (None, None) => (),
            _ => return Err(Error::Invalid(Problem::InvalidRecord)),
        }
    }
    Ok(())
}

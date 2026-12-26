use std::fs::File;

use crate::storage::locks::{
    FileIdentity, FixedControlError as Error, FixedControlProblem as Problem,
};

use super::{CanonicalEpochFrame, EpochIo, EpochLock};

mod owner;

pub(super) struct PinnedGuards {
    pub(super) writer: FileIdentity,
    pub(super) root_use: FileIdentity,
    _root_use_file: File,
    _writer_file: File,
}

pub(super) fn pin(
    frame: &CanonicalEpochFrame<'_>,
    writer: EpochLock<'_>,
    root_use: EpochLock<'_>,
    io: &mut EpochIo<'_>,
) -> Result<PinnedGuards, Error> {
    let expected = &frame.expected.record;
    let _writer_file = owner::verify(frame.paths.writer, expected.scope.writer, &writer, io)?;
    let _root_use_file = owner::verify(frame.paths.root_use, expected.use_lock, &root_use, io)?;
    if !root_use.matches_fixed_header(&frame.coordination_header)? {
        return Err(Error::Invalid(Problem::Changed));
    }
    Ok(PinnedGuards {
        writer: expected.scope.writer,
        root_use: expected.use_lock,
        _root_use_file,
        _writer_file,
    })
}

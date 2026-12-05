//! Checksummed storage records. Consumers verify authority against held state.
mod backup;
mod record;
mod retirement;

pub(crate) use self::backup::BackupRestoreRecord;
pub(crate) use self::retirement::{RetirementLeaf, RetirementStage, RETIREMENT_FRAME_BYTES};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CodecIssue {
    Corrupt,
    Transition,
    #[cfg(test)]
    Stale,
    #[cfg(test)]
    Overflow,
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "maintenance_journal/tests/runtime_retirement_tests.rs"]
mod runtime_retirement_tests;

#[cfg(test)]
#[path = "maintenance_journal/tests/backup_restore_tests.rs"]
mod backup_restore_tests;

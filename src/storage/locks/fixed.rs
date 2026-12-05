mod error;
pub(super) mod locked;
mod open;
pub(super) mod scratch;
pub(super) mod stamp;

pub(crate) use self::error::{FixedControlError, FixedControlProblem};
pub(crate) use self::locked::FixedLockedFile;
pub(crate) use self::open::{open_fixed_control, read_fixed_control};

/// Fixed facts only. Neither a stamp nor an open handle authorizes retirement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FixedControlKind {
    File,
    Directory,
}

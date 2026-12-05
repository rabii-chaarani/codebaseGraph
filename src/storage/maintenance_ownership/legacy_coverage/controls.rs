use crate::storage::locks::FixedControlProblem as Problem;
mod observe;

pub(super) use self::observe::{birth::verify_birth, verify_acknowledged};

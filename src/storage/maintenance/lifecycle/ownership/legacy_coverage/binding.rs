use crate::storage::locks::FixedControlProblem as Problem;
mod coordination;
mod roots;

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) use self::coordination::Coordination;
pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) use self::roots::{
    open_artifact, require_managed, scope_digest,
};

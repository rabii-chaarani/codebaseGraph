mod finish;
mod visit;

use crate::storage::maintenance_budget::GrantExhausted;

pub(super) enum ScopeScan {
    Empty,
    Found,
    Extra,
    Exhausted(GrantExhausted),
}

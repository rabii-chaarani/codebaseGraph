mod view;

use super::{CandidateReport, Work};
use crate::storage::maintenance::collection::budget::{MemoryBox, MemoryReservation};
use crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding;
use std::cell::RefCell;

pub(crate) use view::CandidateHotFrame;

/// Bulk owners remain off the mutation stack. The hot callback borrows these
/// charged frames; dropping it releases only a RefCell borrow, never the work.
pub(crate) struct PreparedCandidate {
    pub(super) _binding: MemoryBox<PreparedTargetBinding>,
    pub(super) work: RefCell<MemoryBox<Work>>,
    pub(super) report: CandidateReport,
    pub(super) _floor: MemoryReservation,
}

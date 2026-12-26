pub(super) mod claim;

use claim::Claim;

pub(super) struct Permission<'a> {
    pub(super) confirmation: Option<Claim<'a>>,
    pub(super) cohort: Option<Claim<'a>>,
    pub(super) automatic: bool,
}

impl Permission<'_> {
    /// The automatic lane checks the actual use leases before opening source state.
    pub(super) fn permits_creation(&self) -> bool {
        self.confirmation.is_some() || self.cohort.is_some() || self.automatic
    }
}

mod accept;
mod verify;

pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) struct Permission {
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) confirmation:
        Option<u64>,
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) cohort: Option<u64>,
}

impl Permission {
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) fn permits_creation(
        &self,
    ) -> bool {
        self.confirmation.is_some() || self.cohort.is_some()
    }
}

pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) use accept::accept;

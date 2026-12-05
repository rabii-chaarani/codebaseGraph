use super::{CursorAddress, MaintenanceCursor, WorkCategory, CATEGORIES};

impl WorkCategory {
    pub(super) fn from_index(index: usize) -> Self {
        [
            Self::Canonical,
            Self::TemporaryOrBackup,
            Self::Run,
            Self::Phase,
            Self::Generation,
            Self::LegacyNative,
            Self::LegacySnapshot,
            Self::DefaultDirect,
        ][index]
    }
}

impl MaintenanceCursor {
    pub(crate) fn new(installation: [u8; 32]) -> Self {
        Self {
            installation,
            next_category: 0,
            after: [None; CATEGORIES],
        }
    }
    pub(crate) fn next_category(&self) -> WorkCategory {
        WorkCategory::from_index(self.next_category as usize)
    }
    pub(crate) fn advance_empty(&mut self, category: WorkCategory) {
        if self.next_category() == category {
            self.next_category = ((category as usize + 1) % CATEGORIES) as u8;
        }
    }
    pub(crate) fn after(&self, category: WorkCategory) -> Option<CursorAddress> {
        self.after[category as usize]
    }

    /// Advance for inspected blocked/unknown entries as well as eligible ones.
    /// Persistence is a separately budgeted caller operation, never performed
    /// by this facts-only module.
    pub(crate) fn inspected(&mut self, category: WorkCategory, address: CursorAddress) {
        self.after[category as usize] = Some(address);
        self.next_category = ((category as usize + 1) % CATEGORIES) as u8;
    }
}

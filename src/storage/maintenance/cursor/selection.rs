use super::{CursorAddress, FairSelection, MaintenanceCursor, WorkCategory, CATEGORIES};

impl MaintenanceCursor {
    pub(crate) fn selection(&self) -> FairSelection {
        FairSelection {
            next_category: self.next_category,
            after: self.after,
            later: [None; CATEGORIES],
            wrap: [None; CATEGORIES],
        }
    }
}

impl FairSelection {
    pub(crate) fn observe(&mut self, category: WorkCategory, address: CursorAddress) {
        let index = category as usize;
        let selected = if self.after[index].is_none_or(|after| address > after) {
            &mut self.later[index]
        } else {
            &mut self.wrap[index]
        };
        if selected.is_none_or(|existing| address < existing) {
            *selected = Some(address);
        }
    }
    pub(crate) fn selected(&self) -> Option<(WorkCategory, CursorAddress)> {
        for delta in 0..CATEGORIES {
            let index = (self.next_category as usize + delta) % CATEGORIES;
            if let Some(address) = self.later[index].or(self.wrap[index]) {
                return Some((WorkCategory::from_index(index), address));
            }
        }
        None
    }
}

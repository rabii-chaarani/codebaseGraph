use super::{Captured, Entry};

impl Captured {
    pub(in super::super) fn push(&mut self, entry: Entry) {
        self.entries[self.count] = Some(entry);
        self.count += 1;
    }

    pub(in super::super) fn install_selector(&mut self, selector: Entry) {
        self.entries[self.count] = Some(selector);
    }
}

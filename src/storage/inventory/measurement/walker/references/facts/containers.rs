use super::Facts;

impl Facts {
    pub(super) fn enter(&mut self) {
        self.depth += 1;
        if self.want_files && self.depth == 2 {
            self.files = true;
            self.valid &= !self.saw_files;
            self.saw_files = true;
        }
        if self.files && self.depth == 3 {
            self.entry_key_seen = false;
        }
        self.want_files = false;
        self.want_schema = false;
    }

    pub(super) fn exit(&mut self) {
        if self.files && self.depth == 2 {
            self.files = false;
        }
        self.depth = self.depth.saturating_sub(1);
    }
}

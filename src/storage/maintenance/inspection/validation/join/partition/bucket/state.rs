use super::{Bucket, Hash};

impl Bucket {
    pub(in super::super::super) fn new() -> Self {
        Self {
            overflow: false,
            first: None,
            diverse: false,
        }
    }

    pub(in super::super::super) fn observe(&mut self, hash: Hash) {
        if let Some(first) = self.first {
            self.diverse |= hash != first;
        } else {
            self.first = Some(hash);
        }
    }

    pub(in super::super::super) fn needs_split(&self) -> bool {
        self.overflow && self.diverse
    }
}

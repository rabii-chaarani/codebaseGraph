use crate::storage::maintenance::lifecycle::admission::{
    CanonicalMutation, EpochAdvance, FixedLockedFile, RootOriginBinding,
};

use super::Held;

impl Held {
    pub(in super::super) fn root_writer(&self) -> &FixedLockedFile {
        self.locks[0].as_ref().unwrap()
    }

    pub(in super::super) fn root_use(&self) -> &FixedLockedFile {
        self.locks[1].as_ref().unwrap()
    }

    pub(in super::super) fn authority(
        &self,
        origin: RootOriginBinding,
        advance: EpochAdvance,
    ) -> CanonicalMutation<'_> {
        CanonicalMutation {
            directory: &self.directory,
            root_use: self.root_use(),
            selector: self.locks[self.selector].as_ref().unwrap(),
            origin,
            advance,
            _same_thread: std::marker::PhantomData,
        }
    }
}

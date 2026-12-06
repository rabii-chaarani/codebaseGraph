use super::{LegacyConfirmationSource, LegacyQuiescenceConfirmation, TargetBinding};

impl<'a> LegacyQuiescenceConfirmation<'a> {
    pub(in crate::storage::maintenance::collection::scheduler::worker::mutation) fn issued(
        binding: &'a TargetBinding,
        generation: &'a u64,
        source: Option<LegacyConfirmationSource>,
    ) -> Self {
        Self {
            binding,
            generation,
            source,
            _same_thread: std::marker::PhantomData,
        }
    }
}

impl LegacyQuiescenceConfirmation<'_> {
    pub(crate) fn binding_digest(&self) -> [u8; 32] {
        self.binding.0
    }
    pub(crate) fn generation(&self) -> u64 {
        *self.generation
    }
    pub(crate) fn source(&self) -> Option<&LegacyConfirmationSource> {
        self.source.as_ref()
    }
}

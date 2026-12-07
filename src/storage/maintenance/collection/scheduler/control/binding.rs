use super::super::cancellation::LegacyMetadata;
use super::super::{TargetBinding, Trigger};
use super::Control;

impl Control {
    pub(in crate::storage::maintenance::collection::scheduler) fn publish_binding(
        &mut self,
        binding: TargetBinding,
        generation: u64,
    ) {
        self.binding = binding;
        self.generation = generation;
        self.confirmation = false;
        self.confirmation_source = None;
        self.snapshot.binding = binding;
        self.snapshot.generation = generation;
        // Old attempt evidence retains the previous binding and generation.
        self.scheduler.request(Trigger::Startup);
    }

    pub(in crate::storage::maintenance::collection::scheduler) fn is_current(
        &self,
        binding: TargetBinding,
        generation: u64,
    ) -> bool {
        !self.stopping && self.generation == generation && self.binding == binding
    }

    pub(in crate::storage::maintenance::collection::scheduler) fn confirmation_metadata(
        &self,
        generation: u64,
    ) -> LegacyMetadata {
        self.confirmation.then(|| {
            (
                generation,
                self.confirmation_source.as_ref().map(|owner| owner.facts()),
            )
        })
    }
}

use super::super::super::cancellation::LegacyMetadata;
use super::super::super::control::Control;
use super::Attempt;

impl Attempt {
    pub(super) fn cancelled(&self, control: &Control) -> bool {
        control.stopping || control.generation != self.generation
    }

    pub(super) fn confirmation_pending(&self, control: &Control) -> bool {
        self.has_confirmation(control)
    }

    pub(super) fn confirmation_metadata(&self, control: &Control) -> LegacyMetadata {
        if control.is_current(self.binding, self.generation) {
            control.confirmation_metadata(self.generation)
        } else {
            None
        }
    }

    fn has_confirmation(&self, control: &Control) -> bool {
        control.is_current(self.binding, self.generation) && control.confirmation
    }
}

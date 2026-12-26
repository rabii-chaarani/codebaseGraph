use crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource;

use super::super::super::control::Control;
use super::{Attempt, LegacyMetadata};

pub(super) struct Claim {
    pub(super) confirmed: bool,
    pub(super) source: Option<LegacyConfirmationSource>,
}

pub(super) fn read(
    control: &mut Control,
    attempt: &Attempt,
    requires_confirmation: bool,
    prepared_metadata: LegacyMetadata,
) -> Option<Claim> {
    let metadata = control.confirmation_metadata(attempt.generation);
    if !control.is_current(attempt.binding, attempt.generation)
        || (requires_confirmation && control.confirmation && metadata != prepared_metadata)
    {
        return None;
    }
    let confirmed = requires_confirmation
        && control.claimed_source.is_none()
        && std::mem::take(&mut control.confirmation);
    let source = if confirmed {
        control.claimed_source = control.confirmation_source.take();
        control.claimed_source.as_ref().map(|owner| owner.facts())
    } else {
        None
    };
    Some(Claim { confirmed, source })
}

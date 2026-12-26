use super::*;
pub(super) fn confirm_empty(descriptor: &BuildDescriptorV2) -> Result<(), String> {
    match process_lifecycle::recover_descriptor(descriptor).map_err(containment_unknown_error)? {
        RecoveryOutcome::Empty => {}
        RecoveryOutcome::Terminated(outcome) if outcome.containment_empty => {}
        RecoveryOutcome::Terminated(outcome) => return Err(containment_unknown_error(outcome)),
        RecoveryOutcome::ContainmentUnknown(reason) => {
            return Err(containment_unknown_error(reason))
        }
    }
    Ok(())
}

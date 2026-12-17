use super::*;
pub(super) fn resolve(d: &BuildDescriptorV2) -> Result<RecoveryOutcome, String> {
    if d.version != 2 {
        return Ok(RecoveryOutcome::ContainmentUnknown(
            "unsupported containment descriptor version; restart daemon".into(),
        ));
    }
    if let Ok(bytes) = fs::read(d.lifecycle_dir.join("receipt.json")) {
        let o: ExitOutcome = serde_json::from_slice(&bytes).map_err(err)?;
        if o.containment_empty {
            return Ok(RecoveryOutcome::Terminated(o));
        }
    }
    if platform::recover_empty(d)? {
        return Ok(RecoveryOutcome::Empty);
    }
    if control(d, "CANCEL recovery").is_err() {
        return Ok(RecoveryOutcome::ContainmentUnknown(
            "guardian unavailable and containment is not proven empty".into(),
        ));
    }
    cancel::wait(d)
}

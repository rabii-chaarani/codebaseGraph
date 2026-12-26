use super::*;
pub(super) fn wait(d: &BuildDescriptorV2) -> Result<RecoveryOutcome, String> {
    let deadline = Instant::now() + DEADLINE + Duration::from_secs(1);
    loop {
        if let Ok(bytes) = fs::read(d.lifecycle_dir.join("receipt.json")) {
            let o: ExitOutcome = serde_json::from_slice(&bytes).map_err(err)?;
            return Ok(if o.containment_empty {
                RecoveryOutcome::Terminated(o)
            } else {
                RecoveryOutcome::ContainmentUnknown(o.to_string())
            });
        }
        if Instant::now() >= deadline {
            return Ok(RecoveryOutcome::ContainmentUnknown(
                "recovery teardown deadline expired".into(),
            ));
        }
        thread::sleep(TICK)
    }
}

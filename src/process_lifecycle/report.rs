use super::*;
pub(super) fn finish(
    d: &BuildDescriptorV2,
    child: &mut platform::Contained,
    state: Supervision,
) -> Result<(), String> {
    let Supervision {
        high_water,
        cancelled,
        supervision_error,
        ..
    } = state;
    let result = child.teardown(Instant::now() + DEADLINE);
    let mut outcome = ExitOutcome {
        success: false,
        code: None,
        signal: None,
        high_water_bytes: high_water,
        cancelled,
        containment_empty: result.is_ok(),
        supervision_error,
    };
    apply(&mut outcome, result);
    write_json(&d.lifecycle_dir.join("receipt.json"), &outcome)
}
fn apply(outcome: &mut ExitOutcome, result: Result<std::process::ExitStatus, String>) {
    match result {
        Ok(status) => {
            outcome.code = status.code();
            #[cfg(unix)]
            {
                use std::os::unix::process::ExitStatusExt;
                outcome.signal = status.signal();
            }
            outcome.success =
                status.success() && !outcome.cancelled && outcome.supervision_error.is_none();
        }
        Err(e) => {
            outcome.supervision_error = Some(format!("containment_unknown: {e}"));
            eprintln!("containment_unknown: {e}");
        }
    }
}

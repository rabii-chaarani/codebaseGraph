use super::*;

pub(super) fn wait(
    child: &mut std::process::Child,
    request_path: &Path,
) -> Result<(std::process::ExitStatus, u64), NativeError> {
    let mut high_water_bytes = 0_u64;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(NativeError::Database(format!(
                    "failed to supervise Ladybug phase: {error}; retain {} until build containment is empty",
                    request_path.display()
                )));
            }
        }
        let observed = sample_process_rss(child.id())
            .unwrap_or(0)
            .saturating_add(sample_process_rss(std::process::id()).unwrap_or(0));
        high_water_bytes = high_water_bytes.max(observed);
        std::thread::sleep(std::time::Duration::from_millis(25));
    };
    Ok((status, high_water_bytes))
}

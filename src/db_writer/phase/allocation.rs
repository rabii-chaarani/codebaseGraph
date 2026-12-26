use super::*;
pub(super) fn allocate_test_phase_memory(
    directory: &Path,
    pid: u32,
) -> Result<Option<Vec<u8>>, String> {
    let trigger = trigger::read(directory, pid)?;
    let Some(text) = trigger else { return Ok(None) };
    let bytes = size(&text)?;
    let mut allocation = Vec::new();
    allocation
        .try_reserve_exact(bytes)
        .map_err(|error| format!("failed to reserve test phase memory: {error}"))?;
    allocation.resize(bytes, 1_u8);
    std::hint::black_box(&allocation);
    let ready_path = directory.join(format!("phase-{pid}.memory.json"));
    let temporary_path = ready_path.with_extension("tmp");
    let readiness = serde_json::json!({ "pid": pid, "bytes": bytes });
    fs::write(&temporary_path, readiness.to_string())
        .and_then(|()| fs::rename(&temporary_path, &ready_path))
        .map_err(|error| format!("failed to write test phase memory readiness: {error}"))?;
    Ok(Some(allocation))
}

pub(super) fn size(text: &str) -> Result<usize, String> {
    let bytes: usize = text
        .trim()
        .parse()
        .map_err(|error| format!("invalid test phase allocation byte count: {error}"))?;
    if bytes == 0 || bytes > 512 * 1024 * 1024 {
        return Err("test phase allocation must be between 1 byte and 512 MiB".into());
    }
    Ok(bytes)
}

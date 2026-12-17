use super::*;
pub(super) fn record_test_phase_result(request: &LadybugWritePhaseRequest) -> Result<(), String> {
    let Some(directory) = std::env::var_os("CODEBASE_GRAPH_TEST_COPY_RESULT_DIR") else {
        return Ok(());
    };
    let directory = PathBuf::from(directory);
    fs::create_dir_all(&directory)
        .map_err(|error| format!("failed to create test phase result directory: {error}"))?;

    let trace = event::encode(request)?;
    let trace_path = directory.join("phases.jsonl");
    let mut trace_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&trace_path)
        .map_err(|error| format!("failed to open test phase results: {error}"))?;
    writeln!(trace_file, "{trace}")
        .map_err(|error| format!("failed to write test phase result: {error}"))?;
    if matches!(&request.phase, LadybugWritePhase::Copy { .. })
        && directory.join("FAIL_AFTER_COPY").exists()
    {
        return Err(
            "COPY result acknowledgement failed: Buffer manager exception: the buffer pool is full"
                .to_string(),
        );
    }
    Ok(())
}

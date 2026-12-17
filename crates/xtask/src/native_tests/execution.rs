use super::*;

pub(super) fn execute(
    commands: &[Vec<String>],
    preflight: Option<&Vec<String>>,
    executable: &Path,
    output: &Path,
    report: &mut Value,
) -> Result<Vec<String>, String> {
    let mut failures = Vec::new();
    for (index, args) in commands.iter().enumerate() {
        listing::record(&index.to_string(), args, executable, output)?;
        let (result, seconds) = execute_one(index, args, executable);
        report["executions"]
            .as_array_mut()
            .unwrap()
            .push(json!({"command":index,"seconds":seconds,"error":result.as_ref().err()}));
        save(output, report)?;
        if let Err(error) = result {
            failures.push(error);
            if index == 0 && preflight == Some(args) {
                break;
            }
        }
    }
    Ok(failures)
}
fn execute_one(index: usize, args: &[String], executable: &Path) -> (Result<(), String>, f64) {
    println!(
        "native test command {}: cargo {}",
        index + 1,
        args.join(" ")
    );
    let now = Instant::now();
    let result = run_command(
        Command::new("cargo")
            .args(args)
            .env("CARGO_BIN_EXE_codebase-graph", executable),
        "native test",
    );
    let seconds = now.elapsed().as_secs_f64();
    println!(
        "native test command {} finished in {seconds:.3}s: {result:?}",
        index + 1
    );
    (result, seconds)
}
pub(super) fn save(output: &Path, report: &Value) -> Result<(), String> {
    fs::write(
        output.join("report.json"),
        serde_json::to_vec_pretty(report).unwrap(),
    )
    .map_err(|e| e.to_string())
}

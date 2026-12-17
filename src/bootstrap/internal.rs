use super::worker::{materialize, write_phase};

pub(super) fn run(args: &[String]) -> Result<(), String> {
    if crate::process_lifecycle::run_internal(args)?.is_some() {
        return Ok(());
    }
    let (command, paths) = args.split_first().ok_or("missing internal command")?;
    match command.as_str() {
        "ladybug-write-phase-v1" | "materialization-worker-v1" => Err(
            "internal protocol v1 is unsupported; restart the codebaseGraph daemon and helpers together".into(),
        ),
        "ladybug-write-phase-v2" => write_phase(paths),
        "materialization-worker-v2" => materialize(paths),
        _ => Err(format!("unknown internal command: {command}")),
    }
}

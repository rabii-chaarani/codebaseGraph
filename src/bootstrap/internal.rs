use super::worker::materialize;

pub(super) fn run(args: &[String]) -> Result<(), String> {
    if crate::process_lifecycle::run_internal(args)?.is_some() {
        return Ok(());
    }
    let (command, paths) = args.split_first().ok_or("missing internal command")?;
    match command.as_str() {
        "materialization-worker-v1" => Err(
            "internal protocol v1 is unsupported; restart the codebaseGraph daemon and helpers together".into(),
        ),
        "materialization-worker-v2" => materialize(paths),
        _ => Err(format!("unknown internal command: {command}")),
    }
}

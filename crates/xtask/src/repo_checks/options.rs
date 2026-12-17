use super::Gate;
pub(super) fn parse(mut args: impl Iterator<Item = String>) -> Result<Gate, String> {
    let mut gate = Gate::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--production" => gate.production = true,
            "--require-conda" => gate.require_conda = true,
            "--release-candidate" => gate.release_candidate = true,
            "--source-sha" | "--confirm" => super::values::value(&mut gate, &arg, args.next())?,
            other => return Err(format!("unknown release-gate option: {other}")),
        }
    }
    if gate.release_candidate && gate.source_sha.is_none() {
        return Err("--release-candidate requires --source-sha".into());
    }
    Ok(gate)
}

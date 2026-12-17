use super::*;
pub(super) fn verify(result: &Value, bundle_root: &Path) -> Result<Value, Value> {
    let (command, args, timeout) = descriptor::parse(result)?;
    let expected = registration::check(result, command, &args, bundle_root)?;
    let output = launch::run(command, &args, timeout)?;
    Ok(report::check(output, &expected))
}

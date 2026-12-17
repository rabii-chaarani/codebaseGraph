mod bundle;
use super::*;
pub(super) fn check(
    result: &Value,
    command: &str,
    args: &[String],
    bundle_root: &Path,
) -> Result<PathBuf, Value> {
    let (server_name, target) = target::resolve(result)?;
    let registration = match inspect_mcp_server(server_name, &target) {
        Ok(Some(registration)) => registration,
        Ok(None) => {
            return Err(verification_error(
                "installed registration could not be read back",
            ))
        }
        Err(error) => {
            return Err(verification_error(&format!(
                "installed registration could not be inspected: {error}"
            )))
        }
    };
    if registration.command != command || registration.args != args {
        return Err(verification_error(
            "installed registration does not match the requested descriptor",
        ));
    }
    bundle::resolve(args, bundle_root)
}

use super::*;
pub(super) fn command_line(spec: &SpawnSpec) -> Result<Vec<u16>, String> {
    let mut command = quote(spec.program.as_os_str())?;
    for arg in &spec.args {
        command.push(b' ' as u16);
        command.extend(quote(arg)?);
    }
    command.push(0);
    Ok(command)
}

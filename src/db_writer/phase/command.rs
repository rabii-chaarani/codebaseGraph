use super::*;

pub(super) fn traced_phase_command(
    executable: &Path,
    _: &LadybugWritePhaseRequest,
    _: &Path,
) -> Result<Command, NativeError> {
    Ok(Command::new(executable))
}

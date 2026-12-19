use super::ClientExecutable;

#[cfg(windows)]
pub(super) fn validate_launch(client: &ClientExecutable, args: &[String]) -> Result<(), String> {
    if client.kind == super::super::ExecutableKind::Batch {
        super::super::validate_batch_script_path(&client.path)?;
        super::super::batch::validate_arguments(args)?;
    }
    Ok(())
}

#[cfg(not(windows))]
pub(super) fn validate_launch(_: &ClientExecutable, _: &[String]) -> Result<(), String> {
    Ok(())
}

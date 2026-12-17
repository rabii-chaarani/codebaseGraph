#[cfg(windows)]
use super::{batch, validate_batch_script_path, ExecutableKind};
use super::{ClientExecutable, Command};

pub(super) fn command(client: &ClientExecutable, args: &[String]) -> Result<Command, String> {
    for arg in args {
        if arg.contains('\0') {
            return Err("client command arguments cannot contain NUL".to_string());
        }
    }

    #[cfg(windows)]
    if client.kind == ExecutableKind::Batch {
        validate_batch_script_path(&client.path)?;
        batch::validate_arguments(args)?;
    }
    let mut command = Command::new(&client.path);
    command.args(args);
    Ok(command)
}

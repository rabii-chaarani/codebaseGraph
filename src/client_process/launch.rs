mod native;
use super::{ClientExecutable, Command};

pub(super) fn command(client: &ClientExecutable, args: &[String]) -> Result<Command, String> {
    for arg in args {
        if arg.contains('\0') {
            return Err("client command arguments cannot contain NUL".to_string());
        }
    }

    native::validate_launch(client, args)?;
    let mut command = Command::new(&client.path);
    command.args(args);
    Ok(command)
}

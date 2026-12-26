use std::{env, fs, path::Path, process::Command};

pub(crate) fn smoke_command(executable: &Path, fixture: &Path) -> Result<Command, String> {
    let mut command = Command::new(executable);
    if cfg!(target_os = "macos") {
        let home = fixture.join("smoke-home");
        fs::create_dir_all(&home).map_err(|error| error.to_string())?;
        for (key, _) in env::vars_os() {
            let name = key.to_string_lossy();
            if name.starts_with("DYLD_") || name.starts_with("OPENSSL_") {
                command.env_remove(key);
            }
        }
        command
            .env("HOME", home)
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin");
    }
    Ok(command)
}

use crate::macos::{load_commands::read_rpaths, run};
use std::{path::Path, process::Command};
pub(super) fn finish(graph: &Path, wiki: &Path, ssl: &Path, crypto: &Path) -> Result<(), String> {
    for path in [graph, wiki, ssl, crypto] {
        for rpath in read_rpaths(path)? {
            let mut command = Command::new("install_name_tool");
            command.args(["-delete_rpath", &rpath]).arg(path);
            run(
                &mut command,
                &format!("remove LC_RPATH from {}", path.display()),
            )?;
        }
    }
    for path in [crypto, ssl, graph, wiki] {
        let mut command = Command::new("codesign");
        command.args(["--force", "--sign", "-"]).arg(path);
        run(&mut command, &format!("ad-hoc sign {}", path.display()))?;
    }
    Ok(())
}

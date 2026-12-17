use crate::support::smoke_command;
use std::io::BufRead;
use std::io::BufReader;
use std::path::Path;
use std::process::Stdio;
mod http;
pub(super) fn run(executable: &Path, bundle: &Path, current_dir: &Path) -> Result<(), String> {
    let mut child = smoke_command(executable, current_dir)?
        .args(["serve"])
        .arg(bundle)
        .args(["--host", "127.0.0.1", "--port", "0"])
        .current_dir(current_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("failed to spawn wiki preview: {error}"))?;

    let result = probe(&mut child);
    let _ = child.kill();
    let _ = child.wait();
    result
}

fn probe(child: &mut std::process::Child) -> Result<(), String> {
    let stderr = child.stderr.take().ok_or("missing wiki preview stderr")?;
    let mut reader = BufReader::new(stderr);
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .map_err(|error| format!("failed to read wiki preview address: {error}"))?;
    let address = address(&line)?;
    http::probe(address)
}
pub(super) fn address(line: &str) -> Result<&str, String> {
    line.trim()
        .strip_prefix("Knowledge Wiki preview: http://")
        .ok_or_else(|| format!("wiki preview did not report its address: {line:?}"))
}

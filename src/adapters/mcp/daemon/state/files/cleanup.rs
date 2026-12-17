use super::*;
use std::{fs, path::Path};
pub(in crate::adapters::mcp::daemon) fn remove_state_if_owned(path: &Path, pid: u32) {
    if read_daemon_state(path)
        .ok()
        .is_some_and(|state| state.pid == pid)
    {
        let _ = fs::remove_file(path);
    }
}

// Worker cleanup joins the progress drain. Never make it wait for a terminal,
// a pipe reader, or the global stderr lock. The response retains the diagnostic.
use std::io::Write;
use std::sync::mpsc::{sync_channel, SyncSender};
use std::sync::OnceLock;

const CAPACITY: usize = 8;
static SINK: OnceLock<Option<SyncSender<String>>> = OnceLock::new();

pub(super) fn send(message: &str) {
    if let Some(tx) = SINK.get_or_init(start) {
        let _ = tx.try_send(format!("{message}\n"));
    }
}

fn start() -> Option<SyncSender<String>> {
    let (tx, rx) = sync_channel::<String>(CAPACITY);
    std::thread::Builder::new()
        .name("disk-advisory".into())
        .spawn(move || {
            for line in rx {
                if let Some(mut output) = duplicate_stderr() {
                    let _ = output.write_all(line.as_bytes());
                }
            }
        })
        .ok()?;
    Some(tx)
}

#[cfg(unix)]
fn duplicate_stderr() -> Option<std::fs::File> {
    use std::os::fd::AsFd;
    std::io::stderr()
        .as_fd()
        .try_clone_to_owned()
        .ok()
        .map(Into::into)
}

#[cfg(windows)]
fn duplicate_stderr() -> Option<std::fs::File> {
    use std::os::windows::io::AsHandle;
    std::io::stderr()
        .as_handle()
        .try_clone_to_owned()
        .ok()
        .map(Into::into)
}

#[cfg(not(any(unix, windows)))]
fn duplicate_stderr() -> Option<std::fs::File> {
    None
}

#[cfg(all(test, unix))]
mod tests;

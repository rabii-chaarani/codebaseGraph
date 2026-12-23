use std::io::Write;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[test]
fn unread_and_broken_stderr_do_not_block_reporting() {
    const CHILD: &str = "CBG_TEST_DISK_ADVISORY_CHILD";
    if std::env::var_os(CHILD).is_some() {
        for _ in 0..1024 {
            super::send("rebuild disk low space");
        }
        return;
    }
    for broken in [false, true] {
        let (reader, mut writer) = UnixStream::pair().unwrap();
        writer.set_nonblocking(true).unwrap();
        loop {
            if let Err(error) = writer.write_all(&[0; 4096]) {
                assert_eq!(error.kind(), std::io::ErrorKind::WouldBlock);
                break;
            }
        }
        writer.set_nonblocking(false).unwrap();
        let _reader = (!broken).then_some(reader);
        let mut child = Command::new(std::env::current_exe().unwrap())
            .env(CHILD, "yes")
            .arg("unread_and_broken_stderr_do_not_block_reporting")
            .stdout(Stdio::null())
            .stderr(Stdio::from(OwnedFd::from(writer)))
            .spawn()
            .unwrap();
        assert_prompt_exit(&mut child);
    }
}

fn assert_prompt_exit(child: &mut std::process::Child) {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(status.success());
            return;
        }
        if start.elapsed() > Duration::from_secs(15) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("advisory blocked exit");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

use super::*;
#[test]
fn recovery_probe_does_not_terminate_a_nonempty_job() {
    struct Fixture {
        child: Option<Contained>,
        directory: PathBuf,
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            // Contained's bounded teardown also runs during assertion unwinding.
            self.child.take();
            let _ = std::fs::remove_dir_all(&self.directory);
        }
    }
    let mut identity = [0_u8; 32];
    getrandom::fill(&mut identity).unwrap();
    let build_id: String = identity.iter().map(|byte| format!("{byte:02x}")).collect();
    let directory = std::env::temp_dir().join(format!("cbg-readonly-probe-{build_id}"));
    create_private_dir(&directory).unwrap();
    let mut fixture = Fixture {
        child: None,
        directory: directory.clone(),
    };
    let mut descriptor = BuildDescriptorV2 {
        version: 2,
        build_id,
        lifecycle_dir: directory.clone(),
        endpoint: String::new(),
        nonce: "b".repeat(64),
        worker_pid: 0,
        guardian_pid: std::process::id(),
        proof: ContainmentProof::Pending,
    };
    let spec = SpawnSpec {
        program: std::env::current_exe().unwrap(),
        guardian_executable: None,
        args: Vec::new(),
        workspace: directory.clone(),
        stderr_path: directory.join("stderr.log"),
        stdout: OutputMode::Null,
        parent_rss_pid: None,
    };
    // Creation establishes real kernel membership while the START gate keeps
    // the test executable from running. No subprocess timing or shell needed.
    fixture.child = Some(Contained::spawn(&spec, &mut descriptor).unwrap());
    let child = fixture.child.as_mut().unwrap();
    assert_eq!(active(child.job.0).unwrap(), 1);
    assert!(!recover_empty(&descriptor).unwrap());
    assert!(
        !child.exited().unwrap(),
        "read-only recovery probe terminated its worker"
    );
    assert_eq!(active(child.job.0).unwrap(), 1);
    child.teardown(Instant::now() + DEADLINE).unwrap();
    assert!(recover_empty(&descriptor).unwrap());
}
#[test]
fn private_file_is_exclusive_noninherited_and_has_protected_dacl() {
    use windows_sys::Win32::Security::{
        Authorization::{GetSecurityInfo, SE_FILE_OBJECT},
        GetSecurityDescriptorControl, DACL_SECURITY_INFORMATION, SE_DACL_PROTECTED,
    };
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("cbg-private-{}-{unique}", std::process::id()));
    create_private_dir(&dir).unwrap();
    let path = dir.join("capability.json");
    let mut file = create_private_file(&path).unwrap();
    std::io::Write::write_all(&mut file, b"private capability").unwrap();
    assert!(create_private_file(&path).is_err());
    let mut flags = 0;
    assert_ne!(
        unsafe { GetHandleInformation(file.as_raw_handle(), &mut flags) },
        0
    );
    assert_eq!(flags & HANDLE_FLAG_INHERIT, 0);
    let mut raw = null_mut();
    assert_eq!(
        unsafe {
            GetSecurityInfo(
                file.as_raw_handle(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                null_mut(),
                null_mut(),
                null_mut(),
                null_mut(),
                &mut raw,
            )
        },
        ERROR_SUCCESS
    );
    let security = SecurityDescriptor(raw);
    let mut control = 0;
    let mut revision = 0;
    assert_ne!(
        unsafe { GetSecurityDescriptorControl(security.0, &mut control, &mut revision) },
        0
    );
    assert_ne!(control & SE_DACL_PROTECTED, 0);
    drop(file);
    assert_eq!(std::fs::read(&path).unwrap(), b"private capability");
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
#[test]
fn filesystem_paths_support_unc_long_paths_and_utf16() {
    let unc = filesystem_path(Path::new(r"\\server\share\日本語")).unwrap();
    assert_eq!(
        unc,
        r"\\?\UNC\server\share\日本語"
            .encode_utf16()
            .chain(Some(0))
            .collect::<Vec<_>>()
    );
    let long = format!(r"C:\{}\file", "x".repeat(300));
    let path = filesystem_path(Path::new(&long)).unwrap();
    assert_eq!(
        path,
        format!(r"\\?\{long}")
            .encode_utf16()
            .chain(Some(0))
            .collect::<Vec<_>>()
    );
    use std::os::windows::ffi::OsStringExt;
    let verbatim = OsString::from_wide(&[92, 92, 63, 92, 67, 58, 92, 0xd800]);
    assert_eq!(
        filesystem_path(Path::new(&verbatim)).unwrap(),
        vec![92, 92, 63, 92, 67, 58, 92, 0xd800, 0]
    );
}
#[test]
fn quoting_preserves_empty_quotes_and_trailing_backslashes() {
    for (input, expected) in [
        ("", "\"\""),
        ("hello world", "\"hello world\""),
        ("a\"b", "\"a\\\"b\""),
        ("x\\", "\"x\\\\\""),
        ("日本語", "\"日本語\""),
    ] {
        assert_eq!(
            quote(OsStr::new(input)).unwrap(),
            expected.encode_utf16().collect::<Vec<_>>()
        );
    }
}
#[test]
fn quoting_preserves_unpaired_surrogates_and_rejects_nul() {
    use std::os::windows::ffi::OsStringExt;
    assert_eq!(
        quote(&OsString::from_wide(&[0xd800])).unwrap(),
        vec![34, 0xd800, 34]
    );
    assert!(quote(&OsString::from_wide(&[0])).is_err());
}

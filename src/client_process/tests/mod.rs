use super::*;
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let root = env::temp_dir();
        for _ in 0..100 {
            let number = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
            let candidate = root.join(format!("c55_{}_{}", std::process::id(), number));
            match fs::create_dir(&candidate) {
                Ok(()) => return Self(candidate),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("could not create test directory: {error}"),
            }
        }
        panic!("could not allocate a unique test directory");
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn touch(path: &Path) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create fixture parent");
    }
    fs::File::create(path).expect("create fixture file");
}

#[cfg(unix)]
fn write_unix_script(path: &Path, marker: &str, mode: u32) {
    use std::os::unix::fs::PermissionsExt;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create fixture parent");
    }
    fs::write(
        path,
        format!("#!/bin/sh\nprintf '%s\\n' '{marker}'\nprintf '%s\\n' \"$@\"\n"),
    )
    .expect("write script fixture");
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
        .expect("set script fixture permissions");
}

#[cfg(unix)]
#[test]
fn unix_path_skips_non_executable_candidates_and_runs_selected_script_with_exact_arguments() {
    let temp = TestDirectory::new();
    let blocked = temp.path().join("blocked/client");
    let runnable = temp.path().join("runnable/client");
    write_unix_script(&blocked, "blocked", 0o644);
    write_unix_script(&runnable, "runnable", 0o755);
    let current_dir = temp.path();
    let path_entries = [
        blocked
            .parent()
            .expect("blocked PATH directory")
            .to_path_buf(),
        runnable
            .parent()
            .expect("runnable PATH directory")
            .to_path_buf(),
    ];

    let selected = discovery::discover_in_path("client", &path_entries, current_dir)
        .expect("discovery")
        .expect("later executable candidate");
    assert_eq!(selected.path, runnable);

    let args = vec!["with spaces".to_string(), "plain".to_string()];
    let output = selected
        .command(&args)
        .expect("construct invocation")
        .output()
        .expect("spawn selected executable");
    assert!(output.status.success());
    assert_eq!(output.stdout, b"runnable\nwith spaces\nplain\n");
}

#[cfg(unix)]
#[test]
fn unix_path_returns_none_for_all_non_executable_candidates_but_keeps_explicit_path_behavior() {
    let temp = TestDirectory::new();
    let blocked = temp.path().join("blocked/client");
    let also_blocked = temp.path().join("also-blocked/client");
    write_unix_script(&blocked, "blocked", 0o644);
    write_unix_script(&also_blocked, "also-blocked", 0o644);
    let current_dir = temp.path();
    let path_entries = [
        blocked
            .parent()
            .expect("blocked PATH directory")
            .to_path_buf(),
        also_blocked
            .parent()
            .expect("second PATH directory")
            .to_path_buf(),
    ];

    assert!(
        discovery::discover_in_path("client", &path_entries, current_dir)
            .expect("PATH discovery")
            .is_none()
    );

    let explicit = discovery::discover_in_path(
        blocked.to_str().expect("UTF-8 fixture path"),
        &[],
        current_dir,
    )
    .expect("explicit-path discovery")
    .expect("explicit non-executable file remains selected");
    assert_eq!(explicit.path, blocked);
}

#[cfg(unix)]
#[test]
fn unix_path_prefers_first_executable_candidate_and_pins_relative_directories() {
    let temp = TestDirectory::new();
    let first = temp.path().join("first/client");
    let second = temp.path().join("second/client");
    write_unix_script(&first, "first", 0o755);
    write_unix_script(&second, "second", 0o755);
    let current_dir = temp.path();
    let path_entries = [PathBuf::from("first"), PathBuf::from("second")];

    let selected = discovery::discover_in_path("client", &path_entries, current_dir)
        .expect("discovery")
        .expect("executable candidate");
    assert_eq!(selected.path, first);
    assert!(selected.path.is_absolute());
}

#[cfg(not(windows))]
#[test]
fn cod55_non_windows_discovery_keeps_exact_filename_semantics() {
    let temp = TestDirectory::new();
    let exact = temp.path().join("client");
    let suffixed = temp.path().join("client.cmd");
    touch(&suffixed);
    let current_dir = env::current_dir().expect("current directory");
    let path_entries = vec![temp.path().to_path_buf()];

    assert!(
        discovery::discover_in_path("client", &path_entries, &current_dir)
            .expect("exact discovery")
            .is_none()
    );
    touch(&exact);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&exact, fs::Permissions::from_mode(0o755))
            .expect("make exact fixture executable");
    }
    let selected = discovery::discover_in_path("client", &path_entries, &current_dir)
        .expect("exact discovery")
        .expect("exact filename selected");
    assert_eq!(selected.path, exact);
}

#[cfg(windows)]
#[test]
fn cod55_windows_path_precedence_and_fixed_suffix_order() {
    let temp = TestDirectory::new();
    let first = temp.path().join("first");
    let second = temp.path().join("second");
    touch(&first.join("cod55-client.bat"));
    touch(&first.join("cod55-client.cmd"));
    touch(&second.join("cod55-client.exe"));
    let current_dir = env::current_dir().expect("current directory");
    let selected = discovery::discover_in_path(
        "cod55-client",
        &[first.clone(), second.clone()],
        &current_dir,
    )
    .expect("discovery")
    .expect("client found");
    assert!(selected.path.is_absolute());
    assert_eq!(selected.path, first.join("cod55-client.cmd"));
    assert_eq!(selected.kind, ExecutableKind::Batch);

    touch(&first.join("cod55-client.exe"));
    let selected =
        discovery::discover_in_path("cod55-client", &[first.clone(), second], &current_dir)
            .expect("discovery")
            .expect("client found");
    assert_eq!(selected.path, first.join("cod55-client.exe"));
    assert_eq!(selected.kind, ExecutableKind::Direct);
}

#[cfg(windows)]
#[test]
fn cod55_windows_rejects_unsupported_suffixes_and_ambiguous_commands() {
    let temp = TestDirectory::new();
    let current_dir = env::current_dir().expect("current directory");
    let path_entries = vec![temp.path().to_path_buf()];
    assert!(absolute_path(Path::new(r"C:relative\client.exe"), &current_dir).is_err());
    touch(&temp.path().join("cod55-client.ps1"));

    assert!(discovery::discover_in_path("cod55-client.ps1", &path_entries, &current_dir).is_err());
    assert!(
        discovery::discover_in_path("cod55-client && whoami", &path_entries, &current_dir).is_err()
    );
    assert!(
        discovery::discover_in_path("cod55-client", &[], &current_dir)
            .expect("fixed suffix lookup")
            .is_none()
    );
}

#[cfg(windows)]
#[test]
fn cod55_windows_explicit_paths_are_supported_and_pinned() {
    let temp = TestDirectory::new();
    let current_dir = env::current_dir().expect("current directory");
    let executable = temp.path().join("client with spaces.exe");
    let batch = temp.path().join("client with spaces.CmD");
    touch(&executable);
    touch(&batch);

    let selected = discovery::discover_in_path(
        executable.to_str().expect("UTF-8 fixture path"),
        &[],
        &current_dir,
    )
    .expect("explicit executable path")
    .expect("executable found");
    assert!(selected.path.is_absolute());
    assert_eq!(selected.path, executable);
    assert_eq!(selected.kind, ExecutableKind::Direct);

    let selected = discovery::discover_in_path(
        batch.to_str().expect("UTF-8 fixture path"),
        &[],
        &current_dir,
    )
    .expect("explicit batch path")
    .expect("batch found");
    assert_eq!(selected.path, batch);
    assert_eq!(selected.kind, ExecutableKind::Batch);
}

#[cfg(windows)]
#[test]
fn cod55_windows_rejects_unsafe_batch_paths_and_arguments_before_spawn() {
    let temp = TestDirectory::new();
    let current_dir = env::current_dir().expect("current directory");
    let unsafe_batch = temp.path().join("client%PATH%.cmd");
    touch(&unsafe_batch);
    let selected = discovery::discover_in_path(
        unsafe_batch.to_str().expect("UTF-8 fixture path"),
        &[],
        &current_dir,
    )
    .expect_err("unsafe script path is rejected during discovery");
    assert!(selected.contains("%"));

    let safe_batch = temp.path().join("client.cmd");
    touch(&safe_batch);
    let selected = discovery::discover_in_path(
        safe_batch.to_str().expect("UTF-8 fixture path"),
        &[],
        &current_dir,
    )
    .expect("safe batch path")
    .expect("batch found");
    assert!(selected.command(&["bad\nargument".to_string()]).is_err());
    assert!(selected.command(&["bad\rargument".to_string()]).is_err());
    assert!(selected.command(&["bad\0argument".to_string()]).is_err());

    let unsafe_verbatim = Path::new(r"\\?\C:\cod55\client.cmd");
    assert!(validate_batch_script_path(unsafe_verbatim).is_err());
}

#[cfg(windows)]
fn compile_argv_capture_fixture(temp: &TestDirectory) -> PathBuf {
    let source = temp.path().join("capture.rs");
    let executable = temp.path().join("argv capture.exe");
    fs::write(
        &source,
        r#"
use std::env;
use std::fs::File;
use std::io::Write;

fn main() {
    let path = env::var_os("CODEBASEGRAPH_ARGV_CAPTURE").expect("capture path");
    let mut output = File::create(path).expect("create capture file");
    for argument in env::args().skip(1) {
        for byte in argument.as_bytes() {
            write!(output, "{byte:02x}").expect("write argument");
        }
        writeln!(output).expect("finish argument");
    }
}
"#,
    )
    .expect("write standalone fixture source");

    // PATH stays inherited and unmodified while rustc runs.
    let output = Command::new("rustc")
        .arg("--edition=2021")
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .expect("rustc must be available on the Windows test runner");
    assert!(
        output.status.success(),
        "rustc failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    executable
}

#[cfg(windows)]
fn write_batch_shim(path: &Path, executable: &Path) {
    let script = format!(
        "@echo off\r\n\"{}\" %*\r\nexit /b %errorlevel%\r\n",
        executable.display()
    );
    fs::write(path, script).expect("write forwarding batch shim");
}

#[cfg(windows)]
fn decode_hex_arguments(path: &Path) -> Vec<String> {
    let contents = fs::read_to_string(path).expect("captured argv");
    contents
        .lines()
        .map(|line| {
            assert_eq!(line.len() % 2, 0);
            let bytes = line
                .as_bytes()
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| {
                    let byte_text = std::str::from_utf8(pair).expect("hex is ASCII");
                    u8::from_str_radix(byte_text, 16).expect("valid hex byte")
                })
                .collect::<Vec<_>>();
            String::from_utf8(bytes).expect("fixture arguments are UTF-8")
        })
        .collect()
}

#[cfg(windows)]
fn run_capture(executable: &ClientExecutable, args: &[String], capture: &Path) -> Vec<String> {
    let mut command = executable
        .command(args)
        .expect("construct client invocation");
    command.env("CODEBASEGRAPH_ARGV_CAPTURE", capture);
    let output = command.output().expect("spawn pinned client executable");
    assert!(
        output.status.success(),
        "client failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    decode_hex_arguments(capture)
}

#[cfg(windows)]
#[test]
fn cod55_windows_native_exe_preserves_arguments_without_batch_restrictions() {
    let temp = TestDirectory::new();
    let fixture = compile_argv_capture_fixture(&temp);
    let current_dir = env::current_dir().expect("current directory");
    let executable = discovery::discover_in_path(
        fixture.to_str().expect("UTF-8 fixture path"),
        &[],
        &current_dir,
    )
    .expect("native executable discovery")
    .expect("compiled executable found");
    let capture = temp.path().join("native-argv.txt");
    let args = vec![
        "with spaces".to_string(),
        String::new(),
        "trailing\\".to_string(),
        "quote\"inside".to_string(),
        "line\r\nbreak".to_string(),
        "& | < > ^ % !".to_string(),
    ];
    assert_eq!(run_capture(&executable, &args, &capture), args);
}

#[cfg(windows)]
#[test]
fn cod55_windows_batch_shims_forward_exact_argv_and_block_injection() {
    let temp = TestDirectory::new();
    let fixture = compile_argv_capture_fixture(&temp);
    let current_dir = env::current_dir().expect("current directory");
    let sentinel = temp.path().join("injection-sentinel.txt");
    let injection = format!("& echo CODE55_INJECTED > {}", sentinel.display());
    let args = vec![
        "with spaces".to_string(),
        String::new(),
        "trailing\\".to_string(),
        "quote\"inside".to_string(),
        "ampersand & pipe | angle < > caret ^ percent % bang !".to_string(),
        "%PATH% %CD% !CD!".to_string(),
        format!("quoted\" & echo CODE55_INJECTED > {}", sentinel.display()),
        injection,
    ];

    for extension in ["cmd", "bat"] {
        let shim_path = temp
            .path()
            .join(format!("forwarder with spaces.{extension}"));
        write_batch_shim(&shim_path, &fixture);
        let shim = discovery::discover_in_path(
            shim_path.to_str().expect("UTF-8 shim path"),
            &[],
            &current_dir,
        )
        .expect("batch discovery")
        .expect("batch script found");
        let capture = temp.path().join(format!("argv-{extension}.txt"));
        assert_eq!(run_capture(&shim, &args, &capture), args);
        assert!(
            !sentinel.exists(),
            "batch arguments executed shell injection"
        );
    }
}
#[test]
fn pinning_rejects_relative_base_only_when_required() {
    let root = env::current_dir().unwrap();
    let relative = Path::new("relative");
    assert_eq!(super::pin::absolute_path(&root, relative).unwrap(), root);
    assert!(super::pin::absolute_path(relative, relative).is_err());
}

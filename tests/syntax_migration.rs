use serde_json::Value;
use std::{fs, path::Path, process::Command};
fn invoke(root: &Path, cmd: &str, extra: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_codebase-graph"))
        .env_remove("CODEBASE_GRAPH_AST_V6")
        .arg(cmd)
        .args(extra)
        .arg("--repo-root")
        .arg(root)
        .arg("--json")
        .output()
        .unwrap()
}
fn run(root: &Path, cmd: &str, extra: &[&str]) -> Value {
    let out = invoke(root, cmd, extra);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}
#[test]
fn default_migration_is_writer_only() {
    let root = std::env::temp_dir().join(format!("migration-direct-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::write(root.join("a.rs"), "fn hello() {}").unwrap();
    assert_eq!(run(&root, "check-health", &[])["pending_migration"], true);
    assert!(!root.join(".codebaseGraph/syntax-v6").exists());
    let built = run(&root, "build", &["--no-git"]);
    assert_eq!(built["storage_format"], "syntax-v6");
    assert_eq!(built["artifacts_rebuilt"], 1);
    assert_eq!(
        run(&root, "codebase-search", &["hello"])["nodes"][0]["id"]["path"],
        "a.rs"
    );
    fs::remove_dir_all(root).unwrap();
}
fn fixture(name: &str, check: impl FnOnce(&Path)) {
    fixture_in(&std::env::temp_dir(), name, check)
}

fn fixture_in(parent: &Path, name: &str, check: impl FnOnce(&Path)) {
    let root = create_fixture(parent, name);
    check(&root);
    fs::remove_dir_all(root).unwrap();
}

fn create_fixture(parent: &Path, name: &str) -> std::path::PathBuf {
    let root = parent.join(format!("syntax-{name}-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::write(root.join("a.rs"), "fn hello() {}").unwrap();
    root
}
#[test]
fn install_refresh_and_held_reader() {
    fixture("install", |root| {
        let result = run(
            root,
            "install",
            &[
                "--mcp-client",
                "none",
                "--skip-mcp-config",
                "--agent-hooks",
                "none",
                "--instructions-target",
                "skip",
            ],
        );
        let path = root.join(".codebaseGraph/syntax-v6");
        let held = codebase_graph::api::SyntaxSnapshot::open(&path).unwrap();
        assert_eq!(result["storage_format"], "syntax-v6");
        assert_eq!(
            result["active_generation"],
            run(root, "check-health", &[])["generation"]
        );
        assert_eq!(result["materialization"]["rebuilt"], 1);
        assert!(result.get("database_path").is_none());
        fs::rename(root.join("a.rs"), root.join("b.rs")).unwrap();
        let watch = invoke(root, "watch", &["--once"]);
        assert!(
            watch.status.success(),
            "{}",
            String::from_utf8_lossy(&watch.stderr)
        );
        assert_eq!(
            run(root, "codebase-search", &["hello"])["nodes"][0]["id"]["path"],
            "b.rs"
        );
        assert!(held.tree("a.rs").is_ok());
        let same = run(root, "build", &[]);
        assert_eq!(same["skipped"], true);
        assert_eq!(same["artifacts_rebuilt"], 0);
    });
}
#[test]
fn refuse_ambiguous_and_unowned_destinations() {
    fixture("foreign", |root| {
        assert!(!invoke(root, "build", &["--db", "other.ldb"])
            .status
            .success());
        let dir = root.join(".codebaseGraph/syntax-v6");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("foreign"), "keep").unwrap();
        assert!(!invoke(root, "build", &[]).status.success());
        assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
    });
}
fn legacy(root: &Path, release: &str, managed: bool) -> std::path::PathBuf {
    let state = root.join(".codebaseGraph");
    fs::create_dir(&state).unwrap();
    let (manifest, db) = if managed {
        let generation = state.join("storage/generations/gen-old");
        fs::create_dir_all(&generation).unwrap();
        let active = r#"{"schema_version":2,"generation_id":"old"}"#;
        fs::write(state.join("storage/active.json"), active).unwrap();
        fs::write(generation.join("metadata.json"), active).unwrap();
        fs::write(generation.join("READY"), "").unwrap();
        fs::write(generation.join("lease.lock"), "").unwrap();
        fs::write(
            state.join("config.json"),
            serde_json::json!({"schema_version":3,"package_version":release}).to_string(),
        )
        .unwrap();
        (
            generation.join("manifest.json"),
            generation.join("graph.ldb"),
        )
    } else {
        let name = root
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .replace('.', "_");
        (
            state.join("manifest.json"),
            state.join(format!("{name}_graph.ldb")),
        )
    };
    fs::write(&db, "legacy bytes").unwrap();
    fs::write(manifest,r#"{"schema_version":5,"ontology":"code_ontology_v1","parser_version":"native-rust-cli-v1","files":{}}"#).unwrap();
    db
}
#[test]
fn preserves_legacy_publications_and_retries_failed_edits() {
    for version in ["4.2.1", "5.2.0"] {
        for managed in [false, true] {
            fixture(&format!("migrate-{version}-{managed}"), |root| {
                let db = legacy(root, version, managed);
                let first = run(root, "build", &[]);
                assert_eq!(first["cleanup_pending"], true);
                assert_eq!(first["diff"]["added"], serde_json::json!(["a.rs"]));
                fs::write(root.join("a.rs"), [255]).unwrap();
                assert!(!invoke(root, "build", &[]).status.success());
                assert_eq!(
                    run(root, "check-health", &[])["generation"],
                    first["active_generation"]
                );
                fs::write(root.join("a.rs"), "fn second() {}").unwrap();
                let edited = run(root, "build", &[]);
                assert_ne!(edited["active_generation"], first["active_generation"]);
                assert_eq!(fs::read_to_string(db).unwrap(), "legacy bytes");
            });
        }
    }
}

#[test]
fn reject_invalid_versions_before_install() {
    for version in [1, 100] {
        fixture(&format!("config-{version}"), |root| {
            let dir = root.join(".codebaseGraph");
            fs::create_dir(&dir).unwrap();
            let config = dir.join("config.json");
            let bytes = serde_json::json!({"schema_version":version}).to_string();
            fs::write(&config, &bytes).unwrap();
            assert!(!invoke(
                root,
                "install",
                &[
                    "--mcp-client",
                    "none",
                    "--skip-mcp-config",
                    "--agent-hooks",
                    "none",
                    "--instructions-target",
                    "skip"
                ]
            )
            .status
            .success());
            assert_eq!(fs::read_to_string(config).unwrap(), bytes);
        });
    }
}
#[test]
fn reject_substituted_store() {
    fixture("owner", |root| {
        run(root, "build", &[]);
        fs::write(
            root.join(".codebaseGraph/syntax-v6/syntax-owner"),
            "changed",
        )
        .unwrap();
        assert!(!invoke(root, "codebase-search", &["hello"]).status.success());
        assert!(!invoke(root, "build", &[]).status.success());
    });
}
#[test]
fn reject_unsupported_direct_manifest_on_install() {
    fixture("unsupported", |root| {
        legacy(root, "5.2.0", false);
        fs::write(root.join(".codebaseGraph/manifest.json"), "{}").unwrap();
        assert!(!invoke(
            root,
            "install",
            &[
                "--mcp-client",
                "none",
                "--skip-mcp-config",
                "--agent-hooks",
                "none",
                "--instructions-target",
                "skip"
            ]
        )
        .status
        .success());
        assert!(!root.join(".codebaseGraph/syntax-v6/active").exists());
    });
}

#[test]
fn plan_uses_current_syntax_inventory_without_publication() {
    fixture("plan", |root| {
        let first = run(root, "plan", &[]);
        assert_eq!(first["would_rebuild"], serde_json::json!(["a.rs"]));
        assert!(!root.join(".codebaseGraph/syntax-v6").exists());
        let generation = run(root, "build", &[])["active_generation"].clone();
        let clean = run(root, "plan", &[]);
        assert_eq!(clean["would_rebuild"], serde_json::json!([]));
        assert_eq!(clean["storage_format"], "syntax-v6");
        assert_eq!(clean["active_generation"], generation);
    });
}

#[test]
fn reject_invalid_generation_metadata() {
    fixture("metadata", |root| {
        let db = legacy(root, "5.2.0", true);
        fs::write(
            db.parent().unwrap().join("metadata.json"),
            r#"{"generation_id":"old","schema_version":100}"#,
        )
        .unwrap();
        assert!(!invoke(root, "build", &[]).status.success());
        assert!(!root.join(".codebaseGraph/syntax-v6/active").exists());
    });
}

#[cfg(unix)]
#[test]
fn reject_managed_symlink_before_writes() {
    fixture("linked", |root| {
        let state = root.join(".codebaseGraph");
        let target = root.join("foreign");
        fs::create_dir(&state).unwrap();
        fs::create_dir(&target).unwrap();
        fs::write(state.join("config.json"), r#"{"schema_version":3}"#).unwrap();
        std::os::unix::fs::symlink(&target, state.join("storage")).unwrap();
        assert!(!invoke(root, "build", &[]).status.success());
        assert_eq!(fs::read_dir(target).unwrap().count(), 0);
    });
}

#[cfg(windows)]
fn restrict_store(path: &Path) -> std::process::Child {
    use std::io::{BufRead, BufReader};
    use std::process::Stdio;
    // Closing stdin on completion or unwind releases the guard. The deny
    // rule applies only to this user and directory, never its children.
    let script = r#"
        $ErrorActionPreference = 'Stop'
        # Set only this directory's DACL without propagating inheritance.
        Add-Type -TypeDefinition @'
using System.ComponentModel;
using System.Runtime.InteropServices;
public static class ScratchDirectory {
    [DllImport("advapi32.dll", CharSet = CharSet.Unicode, ExactSpelling = true, SetLastError = true)]
    private static extern bool SetFileSecurityW(string path, uint info, byte[] descriptor);
    public static void SetDacl(string path, byte[] descriptor) {
        const uint DACL_SECURITY_INFORMATION = 4;
        if (!SetFileSecurityW(path, DACL_SECURITY_INFORMATION, descriptor))
            throw new Win32Exception(Marshal.GetLastWin32Error());
    }
}
'@
        $path = $env:TEST_SYNTAX_STORE
        $section = [Security.AccessControl.AccessControlSections]::Access
        $acl = [IO.Directory]::GetAccessControl($path, $section)
        $saved = $acl.GetSecurityDescriptorBinaryForm()
        $original = $acl.GetSecurityDescriptorSddlForm($section)
        $user = [Security.Principal.WindowsIdentity]::GetCurrent().User
        # Deny write data, append, extended attributes and write attributes.
        # Permit only read and execute. Neither entry is inheritable.
        $acl.SetSecurityDescriptorSddlForm("D:(D;;0x116;;;$user)(A;;FRFX;;;$user)", $section)
        function Check-Restriction {
            $actual = [IO.Directory]::GetAccessControl($path, $section)
            $rules = $actual.GetAccessRules($true, $false, [Security.Principal.SecurityIdentifier])
            if ($rules.Count -ne 2 -or $rules[0].IdentityReference -ne $user -or
                $rules[0].AccessControlType -ne 'Deny' -or
                ([int]$rules[0].FileSystemRights -band 0x116) -ne 0x116) {
                throw 'Missing directory write denial'
            }
        }
        try {
            [ScratchDirectory]::SetDacl($path, $acl.GetSecurityDescriptorBinaryForm())
            Check-Restriction
            [Console]::WriteLine('ready')
            if ([Console]::OpenStandardInput().ReadByte() -ne 33) {
                throw 'Probe ended without the release signal'
            }
            Check-Restriction
        } finally {
            [ScratchDirectory]::SetDacl($path, $saved)
            $restored = [IO.Directory]::GetAccessControl($path, $section)
            if ($restored.GetSecurityDescriptorSddlForm($section) -cne $original) {
                throw 'Store ACL was not restored'
            }
        }
    "#;
    let mut child = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("TEST_SYNTAX_STORE", path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    assert_eq!(line.trim(), "ready");
    child
}

#[cfg(windows)]
fn write_anchor(path: &Path) -> std::io::Result<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::*;
    fs::OpenOptions::new()
        .read(true)
        .access_mode(
            FILE_ADD_FILE
                | FILE_ADD_SUBDIRECTORY
                | FILE_WRITE_ATTRIBUTES
                | FILE_LIST_DIRECTORY
                | FILE_READ_ATTRIBUTES
                | SYNCHRONIZE,
        )
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
}

#[cfg(windows)]
fn enabled_privileges(
    token: &std::os::windows::io::OwnedHandle,
) -> Vec<windows_sys::Win32::Foundation::LUID> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::{
        Foundation::LUID,
        Security::{GetTokenInformation, TokenPrivileges, SE_PRIVILEGE_ENABLED},
    };
    // TOKEN_PRIVILEGES contains a DWORD count and one (LUID, DWORD) per entry.
    let mut words = [0u32; 1024];
    let mut bytes = 0;
    // SAFETY: buffer is DWORD-aligned and its exact byte capacity is supplied.
    let read = unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenPrivileges,
            words.as_mut_ptr().cast(),
            std::mem::size_of_val(&words) as u32,
            &mut bytes,
        )
    };
    assert_ne!(read, 0, "{}", std::io::Error::last_os_error());
    let end = 1 + 3 * words[0] as usize;
    assert_eq!(end * 4, bytes as usize);
    words[1..end]
        .chunks_exact(3)
        .filter(|p| p[2] & SE_PRIVILEGE_ENABLED != 0)
        .map(|p| LUID {
            LowPart: p[0],
            HighPart: p[1] as i32,
        })
        .collect()
}

#[cfg(windows)]
fn disable_reader_privileges(keep_traversal: bool) {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::LUID;
    use windows_sys::Win32::Security::{
        AdjustTokenPrivileges, LookupPrivilegeValueW, LUID_AND_ATTRIBUTES, SE_CHANGE_NOTIFY_NAME,
        TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    let mut raw = null_mut();
    // SAFETY: only this dedicated child's process token is opened and owned.
    let token = unsafe {
        assert_ne!(
            OpenProcessToken(
                GetCurrentProcess(),
                TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
                &mut raw
            ),
            0
        );
        OwnedHandle::from_raw_handle(raw)
    };

    let mut traversal = LUID::default();
    // SAFETY: constant terminated name, local system and valid output.
    assert_ne!(
        unsafe { LookupPrivilegeValueW(null(), SE_CHANGE_NOTIFY_NAME, &mut traversal) },
        0
    );
    let retain = |id: &LUID| {
        keep_traversal && id.LowPart == traversal.LowPart && id.HighPart == traversal.HighPart
    };
    for id in enabled_privileges(&token) {
        if retain(&id) {
            continue;
        }
        let state = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            Privileges: [LUID_AND_ATTRIBUTES {
                Luid: id,
                Attributes: 0,
            }],
        };
        // SAFETY: one initialized entry, only disabling, no previous state requested.
        let disabled = unsafe {
            AdjustTokenPrivileges(token.as_raw_handle(), 0, &state, 0, null_mut(), null_mut())
        };
        assert_ne!(disabled, 0, "{}", std::io::Error::last_os_error());
    }
    assert!(enabled_privileges(&token).iter().all(retain));
}

#[cfg(windows)]
fn assert_store_denies_writes(store: &Path) {
    let anchor = write_anchor(store);
    let denied = fs::create_dir(store.join("write-probe"));
    assert_eq!(
        anchor.unwrap_err().kind(),
        std::io::ErrorKind::PermissionDenied
    );
    assert_eq!(
        denied.unwrap_err().kind(),
        std::io::ErrorKind::PermissionDenied
    );
}

#[test]
fn search_and_health_accept_a_read_only_store() {
    #[cfg(windows)]
    const ISOLATED: [&str; 4] = [
        "--exact",
        "search_and_health_accept_a_read_only_store",
        "--nocapture",
        "--test-threads=1",
    ];
    #[cfg(windows)]
    {
        let parent =
            std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Temp");
        if std::env::args().skip(1).eq(ISOLATED) {
            if let Ok(pid) = std::env::var("CBG_READER_PARENT_PID") {
                let base = parent.join(format!("syntax-readonly-{}", pid.parse::<u32>().unwrap()));
                let root = create_fixture(&base, "reader");
                check_read_only_store(&root);
                println!("restricted reads verified");
                return;
            }
        }
        // The parent owns cleanup because the reader finally loses traversal too.
        fixture_in(&parent, "readonly", |_| {
            let child = Command::new(std::env::current_exe().unwrap())
                .args(ISOLATED)
                .env("CBG_READER_PARENT_PID", std::process::id().to_string())
                .output()
                .unwrap();
            assert!(child.status.success(), "{child:?}");
            assert!(String::from_utf8_lossy(&child.stdout).contains("restricted reads verified"));
        });
    }
    #[cfg(not(windows))]
    fixture("readonly", check_read_only_store);
}

fn check_read_only_store(root: &Path) {
    let generation = run(root, "build", &["--no-git"])["active_generation"].clone();
    let store = root.join(".codebaseGraph").join("syntax-v6");
    #[cfg(unix)]
    let original = {
        use std::os::unix::fs::PermissionsExt;
        let mode = store.metadata().unwrap().permissions();
        fs::set_permissions(&store, fs::Permissions::from_mode(0o555)).unwrap();
        mode
    };
    #[cfg(windows)]
    let mut guard = restrict_store(&store);
    #[cfg(windows)]
    {
        disable_reader_privileges(true);
        assert_store_denies_writes(&store);
    }
    let search = invoke(root, "codebase-search", &["hello"]);
    let health = invoke(root, "check-health", &[]);

    #[cfg(unix)]
    fs::set_permissions(&store, original).unwrap();
    #[cfg(windows)]
    {
        use std::io::Write;
        disable_reader_privileges(false);
        assert_store_denies_writes(&store);
        let release = guard.stdin.take().unwrap().write_all(b"!");
        assert!(guard.wait().unwrap().success());
        release.unwrap();
    }
    assert!(search.status.success(), "{search:?}");
    assert!(health.status.success(), "{health:?}");
    let nodes: Value = serde_json::from_slice(&search.stdout).unwrap();
    let status: Value = serde_json::from_slice(&health.stdout).unwrap();
    assert_eq!(nodes["nodes"][0]["id"]["path"], "a.rs");
    assert!(generation.is_string());
    assert_eq!(status["generation"], generation);
}

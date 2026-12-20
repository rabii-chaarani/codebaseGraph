use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(not(windows))]
use super::configure_command;
use super::{configure_windows_command, ClientConfigEnvironment};

struct TestDir(PathBuf);

impl TestDir {
    fn new(label: &str) -> Self {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "cod55-client-config-{}-{}-{label}",
            std::process::id(),
            NEXT_ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn env_value(command: &Command, name: &str) -> Option<std::ffi::OsString> {
    command
        .get_envs()
        .find(|(key, _)| *key == OsStr::new(name))
        .and_then(|(_, value)| value.map(std::ffi::OsStr::to_os_string))
}

#[test]
fn repository_targets_and_client_overrides_do_not_resolve_a_profile() {
    let repo = Path::new("/workspace/repo");
    let environment = ClientConfigEnvironment {
        home: Some(PathBuf::from("/decoy/home")),
        codex_home: Some(PathBuf::from("relative/codex-home")),
        openclaw_home: Some(PathBuf::from("relative/openclaw-home")),
        ..ClientConfigEnvironment::default()
    };

    let codex_project =
        resolve_client_config_path("codex", "project", repo, &environment, true, || {
            panic!("repository target should not resolve a user profile")
        })
        .unwrap();
    assert_eq!(codex_project, repo.join(".codex/config.toml"));

    let claude_project =
        resolve_client_config_path("claude", "project", repo, &environment, true, || {
            panic!("repository target should not resolve a user profile")
        })
        .unwrap();
    assert_eq!(claude_project, repo.join(".mcp.json"));

    let codex_override =
        resolve_client_config_path("codex", "user", repo, &environment, true, || {
            panic!("Codex override should not resolve a user profile")
        })
        .unwrap();
    assert_eq!(
        codex_override,
        PathBuf::from("relative/codex-home/config.toml")
    );

    let openclaw_override =
        resolve_client_config_path("openclaw", "user", repo, &environment, true, || {
            panic!("OpenClaw override should not resolve a user profile")
        })
        .unwrap();
    assert_eq!(
        openclaw_override,
        PathBuf::from("relative/openclaw-home/mcp.json5")
    );
}

#[test]
fn windows_uses_userprofile_and_ignores_home() {
    let repo = Path::new("/workspace/repo");
    let user_profile = TestDir::new("user-profile");
    let environment = ClientConfigEnvironment {
        home: Some(PathBuf::from("/decoy/home")),
        user_profile: Some(user_profile.path().to_path_buf()),
        ..ClientConfigEnvironment::default()
    };

    let path = resolve_client_config_path("claude", "user", repo, &environment, true, || {
        panic!("valid USERPROFILE should avoid native lookup")
    })
    .unwrap();

    assert_eq!(path, user_profile.path().join(".claude.json"));
}

#[test]
fn windows_uses_native_profile_after_invalid_userprofile() {
    let repo = Path::new("/workspace/repo");
    let native_profile = TestDir::new("native-profile");
    let environment = ClientConfigEnvironment {
        home: Some(PathBuf::from("/decoy/home")),
        user_profile: Some(PathBuf::from("relative/profile")),
        ..ClientConfigEnvironment::default()
    };

    let path = resolve_client_config_path("hermes", "user", repo, &environment, true, || {
        Ok(native_profile.path().to_path_buf())
    })
    .unwrap();

    assert_eq!(path, native_profile.path().join(".hermes/config.yaml"));
}

#[test]
fn windows_fails_when_profile_is_unavailable_or_not_absolute() {
    let repo = Path::new("/workspace/repo");
    let invalid_environment = ClientConfigEnvironment {
        home: Some(PathBuf::from("/decoy/home")),
        user_profile: Some(PathBuf::from("relative/profile")),
        ..ClientConfigEnvironment::default()
    };

    let unavailable =
        resolve_client_config_path("claude", "user", repo, &invalid_environment, true, || {
            Err("access denied".to_string())
        })
        .unwrap_err();
    assert!(unavailable.contains("USERPROFILE"));
    assert!(unavailable.contains("access denied"));

    let missing_environment = ClientConfigEnvironment {
        home: Some(PathBuf::from("/decoy/home")),
        ..ClientConfigEnvironment::default()
    };
    let relative_native =
        resolve_client_config_path("claude", "user", repo, &missing_environment, true, || {
            Ok(PathBuf::from("relative/native-profile"))
        })
        .unwrap_err();
    assert!(relative_native.contains("not a valid absolute directory"));
}

#[test]
fn windows_uses_native_profile_when_userprofile_is_an_absolute_file() {
    let repo = Path::new("/workspace/repo");
    let user_profile_file = TestDir::new("profile-file-parent");
    let invalid_user_profile = user_profile_file.path().join("not-a-directory");
    fs::write(&invalid_user_profile, "file").unwrap();
    let native_profile = TestDir::new("native-profile-for-file-fallback");
    let environment = ClientConfigEnvironment {
        user_profile: Some(invalid_user_profile),
        ..ClientConfigEnvironment::default()
    };

    let path = resolve_client_config_path("claude", "user", repo, &environment, true, || {
        Ok(native_profile.path().to_path_buf())
    })
    .unwrap();

    assert_eq!(path, native_profile.path().join(".claude.json"));
}

#[test]
fn non_windows_keeps_home_default_behavior() {
    let repo = Path::new("/workspace/repo");
    let environment = ClientConfigEnvironment {
        home: Some(PathBuf::from("/home/example")),
        user_profile: Some(PathBuf::from("/windows/decoy")),
        ..ClientConfigEnvironment::default()
    };

    let path = resolve_client_config_path("claude", "user", repo, &environment, false, || {
        panic!("non-Windows resolution must not call the Windows profile lookup")
    })
    .unwrap();
    assert_eq!(path, PathBuf::from("/home/example/.claude.json"));
}

#[test]
fn windows_command_projects_relative_targets_before_child_cwd_changes() {
    let root = TestDir::new("command-projection");
    let original_dir = root.path().join("original");
    let openclaw_dir = root.path().join("openclaw");
    let claude_dir = root.path().join("claude");
    let mut codex = Command::new("fixture");
    assert!(configure_windows_command(
        &mut codex,
        "codex",
        Path::new("selected/config.toml"),
        || Ok(original_dir.clone()),
    )
    .unwrap());
    assert_eq!(
        env_value(&codex, "CODEX_HOME"),
        Some(original_dir.join("selected").into_os_string())
    );
    assert!(env_value(&codex, "HOME").is_none());

    let mut openclaw = Command::new("fixture");
    assert!(configure_windows_command(
        &mut openclaw,
        "openclaw",
        &openclaw_dir.join("mcp.json5"),
        || panic!("absolute target should not need the process CWD"),
    )
    .unwrap());
    assert_eq!(
        env_value(&openclaw, "OPENCLAW_HOME"),
        Some(openclaw_dir.into_os_string())
    );

    let mut claude = Command::new("fixture");
    assert!(configure_windows_command(
        &mut claude,
        "claude",
        &claude_dir.join(".claude.json"),
        || panic!("absolute target should not need the process CWD"),
    )
    .unwrap());
    assert_eq!(
        env_value(&claude, "HOME"),
        env_value(&claude, "USERPROFILE")
    );
    assert_eq!(
        env_value(&claude, "HOME"),
        Some(claude_dir.into_os_string())
    );
}

#[test]
fn unsupported_windows_config_files_are_skipped_without_environment_changes() {
    let mut command = Command::new("fixture");
    command.env("PRESERVE_ME", "yes");

    let supported = configure_windows_command(
        &mut command,
        "codex",
        Path::new("/chosen/arbitrary.toml"),
        || panic!("unsupported targets should be rejected before reading the CWD"),
    )
    .unwrap();

    assert!(!supported);
    assert_eq!(env_value(&command, "PRESERVE_ME"), Some("yes".into()));
    assert!(env_value(&command, "CODEX_HOME").is_none());
}

#[test]
fn windows_claude_project_visibility_uses_the_selected_project_directory() {
    let root = TestDir::new("claude-project-command");
    let target = root.path().join(".mcp.json");
    for client in ["claude", "claude-project"] {
        let mut command = Command::new("fixture");
        assert!(
            configure_windows_command(&mut command, client, &target, || {
                panic!("absolute target must not read the caller CWD")
            })
            .unwrap()
        );
        assert_eq!(command.get_current_dir(), Some(root.path()));
        assert_eq!(command.get_envs().count(), 0);
    }
}

#[cfg(not(windows))]
#[test]
fn non_windows_command_configuration_does_not_change_child_environment() {
    let mut command = Command::new("fixture");

    assert!(
        configure_command(&mut command, "codex", Path::new("/arbitrary/selected.toml")).unwrap()
    );
    assert_eq!(command.get_envs().count(), 0);
}

#[test]
fn project_override_precedes_user_directory_for_codex() {
    let environment = ClientConfigEnvironment {
        codex_home: Some("custom".into()),
        ..Default::default()
    };
    let path = super::paths::resolve_client_config_path(
        "codex",
        "project",
        Path::new("repo"),
        &environment,
        || panic!("project config must not query user profile"),
    )
    .unwrap();
    assert_eq!(path, Path::new("repo/.codex/config.toml"));
}

fn resolve_client_config_path(
    adapter: &str,
    scope: &str,
    repo: &Path,
    environment: &ClientConfigEnvironment,
    windows: bool,
    profile: impl FnOnce() -> Result<PathBuf, String>,
) -> Result<PathBuf, String> {
    super::paths::resolve_client_config_path(adapter, scope, repo, environment, || {
        if windows {
            super::platform::windows_home(environment, profile)
        } else {
            Ok(super::platform::portable_home(environment))
        }
    })
}

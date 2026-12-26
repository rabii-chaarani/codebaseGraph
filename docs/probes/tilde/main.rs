mod address;
use codebase_graph::{db_writer::open_ladybug_database, error::NativeError};
use std::{fs, path::PathBuf};
fn main() {
    let root = PathBuf::from(std::env::var_os("PROBE_ROOT").unwrap());
    assert!(root.is_absolute());
    let native_parent = root.join("tilde-native");
    let cwd = root.join("tilde-probe-cwd/deep");
    fs::create_dir_all(&native_parent).unwrap();
    fs::create_dir_all(&cwd).unwrap();
    std::env::set_current_dir(&cwd).unwrap();
    let native_path = native_parent.join("graph.lbug");
    drop(open_ladybug_database(&native_path, false).unwrap());
    let actual_user_home = PathBuf::from(std::env::var_os("HOME").unwrap());

    let addressed = address::address(&actual_user_home, &native_path);
    assert!(
        matches!(
            open_ladybug_database(&addressed, true),
            Err(NativeError::InvalidInput(_))
        ),
        "expected rejection of {}",
        addressed.display()
    );
    assert!(native_path.exists());
    assert!(!cwd.join("~").exists());
    println!("PASS_REJECTED_TILDE {}", addressed.display());
}

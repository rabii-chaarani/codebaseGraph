use std::path::{Component, Path, PathBuf};
pub fn address(actual_user_home: &Path, native_path: &Path) -> PathBuf {
    assert!(actual_user_home.is_absolute());
    let mut addressed = PathBuf::from("~");
    for component in actual_user_home.components() {
        if matches!(component, Component::Normal(_)) {
            addressed.push("..");
        }
    }
    addressed.push(native_path.strip_prefix("/").unwrap());
    addressed
}
#[test]
fn climbs_once_per_home_component() {
    let path = address(
        std::path::Path::new("/home/user"),
        std::path::Path::new("/tmp/graph.lbug"),
    );
    assert_eq!(path, std::path::Path::new("~/../../tmp/graph.lbug"));
}

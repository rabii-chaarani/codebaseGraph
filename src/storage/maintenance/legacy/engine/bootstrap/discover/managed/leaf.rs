use crate::storage::maintenance::legacy::engine::{RootedDirectory, ORIGIN_NAME};

use crate::storage::layout::generation::validate_generation_id;

pub(super) fn is_untracked(root: &RootedDirectory, name: &[u8]) -> bool {
    if !name.starts_with(b"gen-") || name.len() > 132 {
        return false;
    }
    let Ok(text) = std::str::from_utf8(&name[4..]) else {
        return false;
    };
    if validate_generation_id(text).is_err() {
        return false;
    }
    let Ok(member) = root.open_directory_readonly(name) else {
        return false;
    };
    let database = member.open_readonly_file(b"graph.ldb").is_ok();
    let manifest = member.open_readonly_file(b"manifest.json").is_ok();
    database && manifest && member.open_readonly_file(ORIGIN_NAME).is_err()
}

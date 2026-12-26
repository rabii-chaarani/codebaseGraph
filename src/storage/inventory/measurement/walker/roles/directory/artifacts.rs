use super::Role;

pub(super) fn root_child(name: &[u8]) -> Option<Role> {
    if name == b".legacy-coverage" {
        return Some(Role::Coordination);
    }
    if name.len() == 2 && name.iter().all(u8::is_ascii_hexdigit) {
        return Some(Role::ArtifactShard([name[0], name[1]]));
    }
    temporary(name)
}

pub(super) fn shard_child(
    prefix: [u8; 2],
    name: &[u8],
    active: impl FnOnce() -> bool,
) -> Option<Role> {
    temporary(name).or_else(|| {
        (name.len() == 64 && name.starts_with(&prefix) && name.iter().all(u8::is_ascii_hexdigit))
            .then(|| Role::Artifact { active: active() })
    })
}

fn temporary(name: &[u8]) -> Option<Role> {
    (name.starts_with(b".tmp-") || name.starts_with(b".replaced-")).then_some(Role::Temporary)
}

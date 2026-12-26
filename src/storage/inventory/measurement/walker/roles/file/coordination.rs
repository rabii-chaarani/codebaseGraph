use super::Role;

pub(super) fn common(name: &[u8]) -> bool {
    name.ends_with(b".lock") || matches!(name, b".use-cohort.json" | b".reference.epoch")
}

pub(super) fn for_role(role: Role, name: &[u8]) -> bool {
    let root = matches!(role, Role::State | Role::Managed | Role::Artifacts);
    (name.is_empty() && (root || matches!(role, Role::Generations | Role::ArtifactShard(_))))
        || (root && registered_name(name))
}

fn registered_name(name: &[u8]) -> bool {
    matches!(name, b"config.json" | b"active.json" | b"coordinator.json")
        || name.starts_with(b".reference-")
        || name.starts_with(b".publication.")
}

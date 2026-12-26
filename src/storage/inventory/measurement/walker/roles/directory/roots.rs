use super::Role;

pub(super) fn managed_child(name: &[u8]) -> Option<Role> {
    match name {
        b".legacy-coverage" => Some(Role::Coordination),
        b"generations" => Some(Role::Generations),
        b"artifacts" => Some(Role::Artifacts),
        b"runs" => Some(Role::Run),
        b"phases" => Some(Role::Phase),
        _ => None,
    }
}

pub(super) fn generation_child(active: &[u8], name: &[u8]) -> Option<Role> {
    if name == active {
        Some(Role::ActiveGraph)
    } else {
        name.starts_with(b"gen-").then_some(Role::OtherGeneration)
    }
}

pub(super) fn run_child(name: &[u8]) -> Option<Role> {
    (name.starts_with(b"run-") || matches!(name, b"candidate" | b"staging" | b"workers"))
        .then_some(Role::Run)
}

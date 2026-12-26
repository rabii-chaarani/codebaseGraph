use super::{workspace_file_matches, RootedDirectory, WorkspaceOriginFacts};

pub(in crate::storage::maintenance::collection::candidate::terminal::output) fn workspace_control_present(
    parent: &RootedDirectory,
    origin: &WorkspaceOriginFacts,
) -> std::io::Result<bool> {
    Ok(workspace_file_matches(
        parent,
        &origin.binding.name[..origin.binding.name_len as usize],
        origin.binding.output,
        origin.binding.operation,
    )? || workspace_file_matches(
        parent,
        &origin.intended_name[..origin.intended_name_len as usize],
        origin.binding.output,
        origin.binding.operation,
    )?)
}

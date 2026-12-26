use super::super::Walker;
use super::Role;

mod artifacts;
mod roots;
mod state;

impl Walker<'_> {
    pub(in crate::storage::inventory::measurement::walker) fn child_role(
        &mut self,
        role: Role,
        name: &[u8],
    ) -> Option<Role> {
        match role {
            Role::State => state::state_child(&self.selection.names, name),
            Role::Managed => roots::managed_child(name),
            Role::Generations => roots::generation_child(self.selection.active.get(), name),
            Role::Artifacts => artifacts::root_child(name),
            Role::ArtifactShard(prefix) => artifacts::shard_child(prefix, name, || {
                self.measurement.references_complete && self.references.contains(name)
            }),
            Role::Run => roots::run_child(name),
            Role::Phase => Some(Role::Phase),
            // A recognized parent does not register arbitrary nested directories.
            _ => None,
        }
    }
}

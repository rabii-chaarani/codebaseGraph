use crate::storage::inventory::measurement::statistics::{
    ACTIVE_CACHE, ACTIVE_GRAPH, COORDINATION, LEASED_GENERATION, LEGACY, LIVE_RUN, RECOVERY,
    TEMPORARY, UNKNOWN,
};

use super::Role;

pub(super) fn for_role(role: Role) -> Option<(usize, usize)> {
    Some(match role {
        Role::ActiveGraph => (ACTIVE_GRAPH, 0),
        Role::Artifact { active: true } => (ACTIVE_CACHE, 0),
        Role::Artifact { active: false } => (UNKNOWN, 2),
        Role::Temporary => (TEMPORARY, 1),
        Role::Run => (LIVE_RUN, 1),
        Role::Phase => (RECOVERY, 0),
        Role::Coordination => (COORDINATION, 0),
        Role::Legacy => (LEGACY, 1),
        Role::OtherGeneration => (LEASED_GENERATION, 1),
        _ => return None,
    })
}

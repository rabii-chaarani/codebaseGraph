mod directory;
mod file;

#[derive(Clone, Copy)]
pub(in crate::storage::inventory::measurement) enum Role {
    State,
    Managed,
    Generations,
    ActiveGraph,
    Artifacts,
    ArtifactShard([u8; 2]),
    Artifact { active: bool },
    Temporary,
    Run,
    Phase,
    Coordination,
    Legacy,
    OtherGeneration,
}

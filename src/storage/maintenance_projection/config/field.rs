mod lookup;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConfigField {
    SchemaVersion,
    Repository,
    Storage,
    Database,
    Manifest,
}

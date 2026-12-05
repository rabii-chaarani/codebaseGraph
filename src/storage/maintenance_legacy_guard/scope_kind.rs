/// The discriminants identify the persisted legacy source scopes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum LegacyScopeKind {
    DefaultDirect = 1,
    ManagedGeneration = 2,
    NativeStaging = 3,
    ManagedAdministration = 4,
}

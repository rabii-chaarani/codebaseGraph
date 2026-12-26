mod decode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum LegacyStreamKind {
    Association = 1,
    Staging = 2,
    Backup = 3,
}

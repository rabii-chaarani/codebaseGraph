mod codec;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(in crate::storage::maintenance::legacy::stream) enum Phase {
    Running = 1,
    AwaitCheckpoint = 2,
    AppendIntent = 3,
    Done = 4,
    ResetIntent = 5,
}

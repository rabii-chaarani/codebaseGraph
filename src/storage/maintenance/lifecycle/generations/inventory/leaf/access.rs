use super::GenerationLeaf;
use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::lifecycle::generations::names::NAMES;

impl GenerationLeaf {
    pub(in crate::storage::maintenance::lifecycle::generations) fn from_observation(
        index: usize,
        length: u64,
        stamp: FixedFileStamp,
    ) -> Self {
        Self {
            index: index as u8,
            payload: stamp.identity(),
            byte_len: length,
            stamp,
        }
    }

    pub(crate) fn stamp(&self) -> FixedFileStamp {
        self.stamp
    }
    pub(crate) fn name(&self) -> &'static [u8] {
        NAMES[usize::from(self.index)]
    }
}

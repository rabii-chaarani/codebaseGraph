use super::super::super::allocate;
use super::super::{CandidateError, CleanupMemory};
use super::{MemoryBox, Walk, WORKSPACE_PATH_DEPTH};

impl Walk {
    pub(in crate::storage::maintenance::collection::candidate::terminal::path::walk) fn allocate(
        memory: &CleanupMemory,
    ) -> Result<MemoryBox<Self>, CandidateError> {
        MemoryBox::new(
            Self {
                dirs: std::array::from_fn(|_| None),
                last: [[0; 255]; WORKSPACE_PATH_DEPTH],
                lens: [0; WORKSPACE_PATH_DEPTH],
                path: Some(allocate::path(memory)?),
                scratch: [0; 4096],
            },
            memory,
        )
        .map_err(|_| CandidateError::ResourceLimit)
    }
}

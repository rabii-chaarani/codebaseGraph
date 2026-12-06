use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MemoryBox;

use super::super::work::GenerationWork;

pub(in crate::storage::maintenance::collection::generation_engine) type WorkResult =
    Result<Option<MemoryBox<GenerationWork>>, FixedControlError>;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::MemoryBox;

use super::super::work::GenerationWork;

pub(in crate::storage::maintenance_generation_engine) type WorkResult =
    Result<Option<MemoryBox<GenerationWork>>, FixedControlError>;

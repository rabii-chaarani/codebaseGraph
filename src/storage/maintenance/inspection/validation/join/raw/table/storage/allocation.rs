use crate::storage::maintenance::inspection::validation::{
    CleanupMemory, ResourceLimit, ValidationIssue,
};

use super::Table;
use super::SLOT;
use std::cell::Cell;

impl Table {
    pub(in crate::storage::maintenance::inspection::validation::join::raw) fn new(
        memory: &CleanupMemory,
        capacity: usize,
    ) -> Result<Self, ValidationIssue> {
        if capacity == 0 {
            return Err(ValidationIssue::Resource(ResourceLimit::CeilingExceeded));
        }
        let len = capacity
            .checked_mul(SLOT)
            .ok_or(ValidationIssue::Overflow)?;
        Ok(Self {
            bytes: memory.reserve(len)?.bytes(len)?,
            capacity,
            probes: Cell::new(0),
        })
    }
    pub(in crate::storage::maintenance::inspection::validation::join::raw) fn clear(&mut self) {
        self.bytes.as_mut_slice().fill(0);
    }
}

mod continuity;
mod record;

use super::super::StagingProfile;
use super::StagingRowWitness;

pub(super) struct Chunks {
    last_name: [u8; 255],
    last_len: usize,
    last_row: Option<StagingRowWitness>,
    last_profile: Option<StagingProfile>,
}

impl Default for Chunks {
    fn default() -> Self {
        Self {
            last_name: [0; 255],
            last_len: 0,
            last_row: None,
            last_profile: None,
        }
    }
}

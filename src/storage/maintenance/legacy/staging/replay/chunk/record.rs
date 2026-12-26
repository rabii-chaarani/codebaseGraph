mod rows;

use super::super::segment::Segment;
use super::{continuity, Chunks, StagingRowWitness};

impl Chunks {
    pub(in crate::storage::maintenance::legacy::staging::replay) fn record_payload(
        &mut self,
        segment: &Segment,
    ) {
        let row = segment.address();
        if self
            .last_profile
            .is_some_and(|prior| !continuity::same(prior, row.profile))
        {
            self.last_row = None;
        }
        self.last_name = row.name;
        self.last_len = usize::from(row.name_len);
        self.last_profile = Some(row.profile);
    }

    pub(in crate::storage::maintenance::legacy::staging::replay) fn record_row(
        &mut self,
        row: StagingRowWitness,
    ) {
        self.last_row = Some(row);
    }
}

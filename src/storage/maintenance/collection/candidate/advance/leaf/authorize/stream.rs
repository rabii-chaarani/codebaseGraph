use super::super::super::super::stream_frame;
use super::{CanonicalMutation, Plan};
use crate::storage::locks::read_fixed_range;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::advance::leaf::error::invalid;

impl Plan<'_> {
    pub(super) fn verify_stream(
        &self,
        mutation: &CanonicalMutation<'_>,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        if mutation.origin_scope() != self.leaf.scope {
            return Err(invalid());
        }
        grant.check_time()?;
        let stream = mutation
            .directory()
            .open_readonly_file(b".publication.stream")?;
        self.stream_stamp.recheck(&stream)?;
        let mut frame = [0; 512];
        grant.check_time()?;
        read_fixed_range(&stream, self.leaf.stream_offset, &mut frame)?;
        if frame != stream_frame(self.leaf) {
            return Err(invalid());
        }
        Ok(())
    }
}

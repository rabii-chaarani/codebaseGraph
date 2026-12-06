use super::StreamEffect;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::admission::PrivateMetadataMutation;

impl StreamEffect {
    pub(in crate::storage::maintenance::legacy::stream::step) fn apply(
        &self,
        mutation: &mut PrivateMetadataMutation<'_>,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        match self {
            Self::None => Ok(()),
            Self::Append { offset, wire } => mutation.append_frame(*offset, wire.as_slice(), grant),
            Self::Reset { offset } => mutation.reset_stream(*offset, grant),
        }
    }
}

use super::StreamEffect;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_admission::PrivateMetadataMutation;
use crate::storage::maintenance_budget::MutationGrant;

impl StreamEffect {
    pub(in crate::storage::maintenance_legacy_stream::step) fn apply(
        &self,
        mutation: &mut PrivateMetadataMutation<'_>,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        match self {
            Self::None => Ok(()),
            Self::Append { offset, frame } => {
                mutation.append_frame(*offset, frame.bytes.as_slice(), grant)
            }
            Self::Reset { offset } => mutation.reset_stream(*offset, grant),
        }
    }
}

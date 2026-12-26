use crate::storage::maintenance::{
    collection::budget::MutationGrant,
    lifecycle::admission::{AdmissionError, PreparedControlUpdate, PrivateMetadataMutation},
};

pub(super) fn publish(
    mutation: &mut PrivateMetadataMutation<'_>,
    grant: &mut MutationGrant,
    reset: Option<u64>,
    update: &PreparedControlUpdate,
) -> Result<(), AdmissionError> {
    if let Some(len) = reset {
        mutation.reset_stream(len, grant)?;
    }
    mutation.publish_control(update, grant)
}

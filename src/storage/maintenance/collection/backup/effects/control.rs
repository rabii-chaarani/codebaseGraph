use crate::storage::maintenance::collection::backup::{
    admission, FixedControlError, MutationGrant, PreparedControlUpdate, PreparedPrivateMetadata,
};

pub(super) fn publish(
    metadata: &mut PreparedPrivateMetadata,
    update: &PreparedControlUpdate,
    reset_stream: Option<u64>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    admission::with_private_metadata(
        metadata,
        grant,
        update.effects() + usize::from(reset_stream.is_some()) * 2,
        &mut |mutation, grant| {
            if let Some(len) = reset_stream {
                mutation.reset_stream(len, grant)?;
            }
            mutation.publish_control(update, grant)
        },
    )
}

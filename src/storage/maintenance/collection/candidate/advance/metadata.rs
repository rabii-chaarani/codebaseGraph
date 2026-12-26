use super::super::{PreparedAppend, Work};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::admission::{
    with_private_metadata, PreparedControlUpdate, PreparedPrivateMetadata,
};

pub(super) fn publish(
    prepared: &mut PreparedPrivateMetadata,
    update: &PreparedControlUpdate,
    append: Option<&PreparedAppend>,
    reset: Option<u64>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let effects =
        update.effects() + usize::from(append.is_some()) * 3 + usize::from(reset.is_some()) * 2;
    with_private_metadata(prepared, grant, effects, &mut |mutation, grant| {
        if let Some(append) = append {
            mutation.append_frame(append.offset, &append.frame, grant)?;
        }
        if let Some(length) = reset {
            mutation.reset_stream(length, grant)?;
        }
        mutation.publish_control(update, grant)
    })
}

pub(super) fn apply(work: &mut Work, grant: &mut MutationGrant) -> Result<(), FixedControlError> {
    let Work::Metadata {
        prepared,
        update,
        append,
        reset,
    } = work
    else {
        unreachable!("only private metadata is dispatched here");
    };
    publish(prepared, update, append.as_ref(), *reset, grant)
}

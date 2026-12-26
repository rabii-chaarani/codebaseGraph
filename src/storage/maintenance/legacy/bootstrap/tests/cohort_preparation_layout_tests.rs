use super::*;
#[test]
fn accepted_administrative_cohort_keeps_binding_image_out_of_fixed_owner_layout() {
    // A small enrollment-only owner crosses preparation stages. Original
    // inline binding copies exceeded this bound; its image stays charged.
    assert!(std::mem::size_of::<AcceptedLegacyRootCohort>() <= 2048);
    let _: fn(AcceptedLegacyRootCohort) = |cohort| {
        let _: std::cell::RefCell<
            crate::storage::maintenance::collection::budget::MemoryBox<PreparedTargetBinding>,
        > = cohort.target_binding;
    };
}

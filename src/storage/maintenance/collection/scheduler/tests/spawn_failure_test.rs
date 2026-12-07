use super::runtime::StartError;
use super::worker::INJECT_SPAWN_FAILURE;
use super::*;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
struct Admission;
impl MaintenanceAdmission for Admission {
    type Permit = ();
    fn try_acquire(&self) -> Option<()> {
        unreachable!()
    }
    fn stop_admission(&self) {}
}
struct NeverCreated;
impl MaintenanceDriver for NeverCreated {
    type Work = ();
    fn prepare(
        &mut self,
        _: TargetBinding,
        _: &Cancellation<'_>,
        _: &CleanupMemory,
    ) -> Result<Option<()>, DriverError> {
        unreachable!()
    }
    fn mutate(
        &mut self,
        _: &(),
        _: &mut MutationGrant,
        _: Option<&LegacyQuiescenceConfirmation<'_>>,
    ) -> Result<AttemptOutcome, DriverError> {
        unreachable!()
    }
}
#[test]
fn dc_driver_spawn_failure_releases_all_startup_reservations_without_factory() {
    let memory = CleanupMemory::new(1024 * 1024).unwrap();
    let floor = memory.used();
    INJECT_SPAWN_FAILURE.with(|flag| flag.set(true));
    let result = MaintenanceRuntime::start::<NeverCreated, _>(
        memory.clone(),
        TargetBinding([1; 32]),
        Admission,
        |_| unreachable!("spawn failed before factory"),
    );
    assert!(matches!(result, Err(StartError::SpawnFailed)));
    assert_eq!(memory.used(), floor);
}

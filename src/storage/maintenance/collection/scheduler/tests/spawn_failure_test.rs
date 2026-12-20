use super::runtime::StartError;
use super::worker::INJECT_SPAWN_FAILURE;
use super::*;
use crate::storage::maintenance::collection::budget::CleanupMemory;
struct Admission;
impl MaintenanceAdmission for Admission {
    type Permit = ();
    fn try_acquire(&self) -> Option<()> {
        unreachable!()
    }
    fn stop_admission(&self) {}
}
use super::tests::NeverCreated;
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

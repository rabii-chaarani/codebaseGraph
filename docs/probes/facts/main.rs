#[path = "../../../src/storage"]
#[allow(dead_code, unused_imports)]
mod storage {
    pub mod maintenance {
        pub mod cursor;
        pub mod collection {
            pub mod budget;
            pub mod json;
        }
    }
}
mod allocation;
mod allocator;
mod concurrent;
mod differential;
mod rotation;
mod watch;
fn main() {
    allocation::allocation_checks();
    concurrent::concurrent_checks();
    let (differentials, boundaries) = differential::json_checks();
    let corruptions = rotation::cursor_checks();
    let mut grant = storage::maintenance::collection::budget::MutationGrant::start();
    grant.take_entries(100).unwrap();
    assert!(grant.check_time().is_ok());
    assert!(grant.take_entry().is_err());
    println!("{{\"allocation_failure_and_lifetime\":\"passed\",\"exclusive_ceiling_races\":16,\"json_mutation_differentials\":{differentials},\"json_boundaries\":{boundaries},\"cursor_restart_selections\":32,\"cursor_bit_corruptions\":{corruptions},\"entry_101\":\"rejected\"}}");
}

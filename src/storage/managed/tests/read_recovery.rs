use super::{prepared, store};
use crate::storage::locks::{try_open_locked, LockMode};
use std::{sync::mpsc, thread, time::Duration};

#[test]
fn managed_read_recovery_defers_while_state_is_busy_and_writer_recovery_still_waits() {
    use crate::storage::maintenance::collection::budget::CleanupMemory;

    let (root, store) = store("read-state-busy-terminal");
    let mut session = prepared(&store);
    let workspace = session.take_workspace().unwrap();
    let run = workspace.root().to_path_buf();
    workspace.finish().unwrap();
    session.finish_without_cleanup();
    assert!(run.exists(), "terminal registered run should be retained");

    let domain =
        crate::storage::maintenance::lifecycle::ownership::ReferenceDomain::managed(store.layout())
            .unwrap();
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    crate::storage::maintenance::lifecycle::controls::prepare_terminal_workspace_boxed(
        &run, &domain, &memory,
    )
    .unwrap();

    let state = store.open_state_lock(LockMode::Shared).unwrap();
    let read_store = store.clone();
    let (sender, receiver) = mpsc::channel();
    let (started_sender, started_receiver) = mpsc::channel();
    let read = thread::spawn(move || {
        started_sender.send(()).unwrap();
        sender.send(read_store.recover_for_read()).unwrap();
    });
    started_receiver
        .recv_timeout(Duration::from_secs(1))
        .expect("read recovery thread did not start");
    let read_result = receiver.recv_timeout(Duration::from_millis(250));
    if read_result.is_err() {
        drop(state);
        let resumed = receiver
            .recv_timeout(Duration::from_secs(2))
            .expect("read recovery did not resume after releasing state.lock")
            .unwrap();
        read.join().unwrap();
        fs_cleanup(&root);
        panic!("read recovery blocked on state.lock instead of deferring: {resumed:?}");
    }
    let deferred = read_result.unwrap().unwrap();
    read.join().unwrap();
    assert_eq!(deferred.janitor.deferred_reason, Some("managed_state_busy"));
    assert!(deferred.janitor.pending);
    assert!(!deferred.recovery.observation_complete);
    assert!(
        try_open_locked(store.layout().writer_lock_path(), LockMode::Exclusive)
            .unwrap()
            .is_some(),
        "read recovery retained writer.lock after deferring"
    );

    // Required recovery remains blocking while a coordinated reader holds the
    // shared state lease. Only health/read-side recovery uses the try policy.
    let writer = store.open_writer_lock().unwrap();
    let required_store = store.clone();
    let (sender, receiver) = mpsc::channel();
    let (started_sender, started_receiver) = mpsc::channel();
    let required = thread::spawn(move || {
        started_sender.send(()).unwrap();
        sender
            .send(required_store.recover_required_with_owned_writer(&writer))
            .unwrap();
    });
    started_receiver
        .recv_timeout(Duration::from_secs(1))
        .expect("writer recovery thread did not start");
    assert!(
        receiver.recv_timeout(Duration::from_millis(250)).is_err(),
        "writer-owned required recovery must not defer behind state.lock"
    );
    drop(state);
    receiver
        .recv_timeout(Duration::from_secs(2))
        .expect("writer-owned required recovery did not resume")
        .unwrap();
    required.join().unwrap();

    fs_cleanup(&root);
}

fn fs_cleanup(root: &std::path::Path) {
    std::fs::remove_dir_all(root).unwrap();
}

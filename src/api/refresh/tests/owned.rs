use super::*;
use crate::api::core::ApiCore;
use crate::api::refresh::state::clock::unix_ms;
use crate::api::refresh::supervisor::RefreshServiceExit;
use std::sync::mpsc;
use std::{fs, time::Duration};

struct ReleaseOnDrop(Option<mpsc::Sender<()>>);
impl ReleaseOnDrop {
    fn release(&mut self) {
        if let Some(sender) = self.0.take() {
            let _ = sender.send(());
        }
    }
}
impl Drop for ReleaseOnDrop {
    fn drop(&mut self) {
        self.release();
    }
}

#[test]
fn refresh_owned_join_ignores_retained_core_clones_and_has_no_cycle() {
    let state = Arc::new(RefreshState::with_config(RefreshServiceConfig::default()));
    let weak = Arc::downgrade(&state);
    let core = ApiCore::for_coordinator(Some(state.clone()));
    let clones = [core.clone(), core.clone()];
    let (started, ready) = mpsc::channel();
    let mut runtime = spawn_refresh_task(state.clone(), move |state| {
        state.set_backend("poll");
        started.send(()).unwrap();
        while !state.is_stopping() {
            thread::yield_now();
        }
        Ok(RefreshServiceExit::StoppedAfterDrain)
    });
    ready.recv_timeout(Duration::from_secs(5)).unwrap();
    runtime.stop_and_join();
    assert!(!state.snapshot().task_alive);
    assert_eq!(state.snapshot().state, "stopped");
    assert_eq!(clones[0].operations().len(), core.operations().len());
    drop(runtime);
    drop(state);
    drop(clones);
    drop(core);
    assert!(
        weak.upgrade().is_none(),
        "runtime/state/Core ownership cycle"
    );
}

struct SlowResource {
    entered: mpsc::Sender<()>,
    release: mpsc::Receiver<()>,
}
impl Drop for SlowResource {
    fn drop(&mut self) {
        let _ = self.entered.send(());
        let _ = self.release.recv();
    }
}
#[test]
fn refresh_owned_join_waits_for_resource_drop_without_early_stopped_or_status_lock() {
    let state = Arc::new(RefreshState::with_config(RefreshServiceConfig::default()));
    let (started, ready) = mpsc::channel();
    let (entered, disposing) = mpsc::channel();
    let (release, released) = mpsc::channel();
    let mut runtime = spawn_refresh_task(state.clone(), move |state| {
        let _resource = SlowResource {
            entered,
            release: released,
        };
        state.set_backend("poll");
        started.send(()).unwrap();
        while !state.is_stopping() {
            thread::yield_now();
        }
        Ok(RefreshServiceExit::StoppedAfterDrain)
    });
    let mut release = ReleaseOnDrop(Some(release));
    ready.recv_timeout(Duration::from_secs(5)).unwrap();
    runtime.request_stop();
    disposing.recv_timeout(Duration::from_secs(5)).unwrap();
    let (done, drained) = mpsc::channel();
    let joiner = thread::spawn(move || {
        runtime.stop_and_join();
        done.send(()).unwrap();
    });
    assert!(state.status_is_unlocked());
    assert!(state.snapshot().task_alive);
    assert_ne!(state.snapshot().state, "stopped");
    assert!(drained.try_recv().is_err());
    release.release();
    drained.recv_timeout(Duration::from_secs(5)).unwrap();
    joiner.join().unwrap();
    assert_eq!(state.snapshot().state, "stopped");
    assert!(!state.snapshot().task_alive);
}

#[test]
fn refresh_owned_terminal_disposition_survives_stop_disable_failure_and_panic_races() {
    for outcome in 0..3 {
        let state = Arc::new(RefreshState::with_config(RefreshServiceConfig::default()));
        let (entered, ready) = mpsc::channel();
        let (release, released) = mpsc::channel();
        let mut runtime = spawn_refresh_task(state.clone(), move |_| {
            entered.send(()).unwrap();
            let _ = released.recv();
            match outcome {
                0 => Ok(RefreshServiceExit::LegacyDisabled("legacy witness".into())),
                1 => Err("primary failure witness".into()),
                _ => panic!("primary panic witness"),
            }
        });
        let mut release = ReleaseOnDrop(Some(release));
        ready.recv_timeout(Duration::from_secs(5)).unwrap();
        runtime.request_stop();
        release.release();
        runtime.stop_and_join();
        let status = state.snapshot();
        assert!(!status.task_alive);
        if outcome == 0 {
            assert_eq!(status.state, "disabled");
            assert_eq!(status.backend, "disabled");
            assert!(!status.enabled);
            assert_eq!(status.last_error.as_deref(), Some("legacy witness"));
        } else {
            assert_eq!(status.backend, "failed");
            assert!(status
                .last_error
                .as_deref()
                .unwrap()
                .contains(if outcome == 1 {
                    "primary failure witness"
                } else {
                    "panicked"
                }));
        }
    }
}

struct PanicPayload;
impl Drop for PanicPayload {
    fn drop(&mut self) {
        panic!("refresh payload destructor");
    }
}
#[test]
fn refresh_owned_join_publishes_failure_if_panic_payload_disposal_panics() {
    let state = Arc::new(RefreshState::with_config(RefreshServiceConfig::default()));
    let mut runtime = spawn_refresh_task(state.clone(), |_| std::panic::panic_any(PanicPayload));
    runtime.stop_and_join();
    assert_eq!(state.snapshot().backend, "failed");
    assert!(!state.snapshot().task_alive);
    assert!(state
        .snapshot()
        .last_error
        .as_deref()
        .unwrap()
        .contains("panicked"));
}

#[test]
fn refresh_owned_precancelled_startup_skips_resolution_and_resources() {
    let root = std::env::temp_dir().join(format!(
        "refresh-precancelled-{}-{}",
        std::process::id(),
        unix_ms()
    ));
    fs::create_dir(&root).unwrap();
    let cancellation = RefreshCancellation::default();
    cancellation.request_stop();
    let mut runtime = start_refresh_service(
        RepoSelector {
            repo_root: Some(root.clone()),
            config_path: None,
            db_path: None,
            manifest_path: None,
        },
        RefreshServiceConfig::default(),
        cancellation,
    );
    let state = runtime.state();
    runtime.stop_and_join();
    assert_eq!(state.snapshot().state, "stopped");
    assert_eq!(state.snapshot().effective_root, None);
    assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
    fs::remove_dir(root).unwrap();
}

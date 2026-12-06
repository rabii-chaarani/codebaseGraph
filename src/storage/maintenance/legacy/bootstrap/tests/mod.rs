mod closed_version_wire;

use super::*;
use crate::storage::inventory::default_direct;
use crate::storage::layout::direct::DirectLayout;
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::legacy::guard::LegacyPhase;
use std::cell::RefCell;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use {
    crate::storage::locks, crate::storage::locks::FixedControlProblem as Problem,
    crate::storage::locks::LockMode,
};
fn target() -> MaintenanceTarget {
    let mut nonce = [0; 16];
    getrandom::fill(&mut nonce).unwrap();
    let root = std::env::temp_dir().join(format!(
        "legacy-enrollment-{:032x}",
        u128::from_le_bytes(nonce)
    ));
    let state = root.join(".codebaseGraph");
    std::fs::create_dir_all(state.join("storage/artifacts")).unwrap();
    std::fs::create_dir(state.join("artifacts")).unwrap();
    std::fs::create_dir(state.join("native-staging")).unwrap();
    std::fs::write(state.join("config.json"), br#"{"schema_version":3}"#).unwrap();
    let root = std::fs::canonicalize(root).unwrap();
    let state = root.join(".codebaseGraph");
    let target = MaintenanceTarget {
        repository_root: root,
        state_root: state,
        storage_root: None,
        direct_pair: None,
        config_path: None,
    };
    let pair = default_direct(&target);
    std::fs::write(
        &pair.database,
        b"control exclusion fixture, not origin evidence",
    )
    .unwrap();
    std::fs::write(&pair.manifest, b"{}").unwrap();
    target
}
#[test]
fn dc_legacy_real_dispatcher_claim_enrolls_and_explicit_rebuild_invalidates_original_owner() {
    struct Work {
        scope: MemoryBox<PreparedLegacyScope>,
        memory: CleanupMemory,
        pair: DirectPair,
        owner: Option<LegacySourceOwner>,
        done: bool,
    }
    let target = target();
    let cleanup = target.repository_root.clone();
    let seen = Arc::new(AtomicBool::new(false));
    let output = seen.clone();
    let request_target = target.clone();
    // A legacy target challenge belongs to the retained runtime witness;
    // recapturing it would generate a new challenge on every preparation.
    let mut retained_binding: Option<MemoryBox<PreparedTargetBinding>> = None;
    let snapshot =
        crate::storage::maintenance::collection::scheduler::with_claimed_legacy_confirmation(
            Some(&request_target),
            Arc::new(crate::coordinator::ExecutionDispatcher::default()),
            move |memory, request, parked: Option<MemoryBox<RefCell<Work>>>| {
                let resuming = parked.is_some();
                let work = if let Some(work) = parked {
                    work
                } else {
                    let binding = retained_binding.get_or_insert_with(|| {
                        MemoryBox::new(
                        crate::storage::maintenance::lifecycle::admission::prepare_target_binding(
                            &target, memory,
                        )
                        .unwrap(),
                        memory,
                    )
                    .unwrap()
                    });
                    let pair = default_direct(&target);
                    let scope = prepare_legacy_scope(
                        &target,
                        binding,
                        LegacyScope::DefaultDirect {
                            pair: &pair,
                            artifact_root: &target.state_root.join("artifacts"),
                        },
                        true,
                        memory,
                    )
                    .unwrap();
                    MemoryBox::new(
                        RefCell::new(Work {
                            scope,
                            memory: memory.clone(),
                            pair,
                            owner: None,
                            done: false,
                        }),
                        memory,
                    )
                    .unwrap()
                };
                let binding;
                {
                    let mut work = work.borrow_mut();
                    let Work {
                        scope,
                        memory,
                        pair,
                        owner,
                        done,
                    } = &mut *work;
                    binding = crate::storage::maintenance::collection::scheduler::TargetBinding(
                        scope.binding.digest(),
                    );
                    if let Some(owner) = owner.as_ref() {
                        // All codec work and the actual primary rebuild hook run
                        // after the previous collector permit has been released.
                        let original = owner.closed_version();
                        let mut wire = [0; 512];
                        original.encode_checkpoint(&mut wire);
                        let restored = LegacyClosedVersion::decode_checkpoint(&wire).unwrap();
                        assert!(restored.same_job_source(&original));
                        assert!(
                            crate::storage::maintenance::legacy::guard::before_native_open(
                                &pair.database
                            )
                            .is_err()
                        );
                        let writer = locks::open_locked(
                            DirectLayout::new(&pair.database, &pair.manifest).writer_lock_path(),
                            LockMode::Exclusive,
                        )
                        .unwrap();
                        crate::storage::maintenance::legacy::guard::reactivate_legacy_source(
                            &pair.database,
                            &pair.manifest,
                            &writer,
                        )
                        .unwrap();
                        drop(writer);
                        assert!(!owner.is_current(memory).unwrap());
                        assert!(
                            crate::storage::maintenance::legacy::guard::before_native_open(
                                &pair.database
                            )
                            .unwrap()
                            .is_some()
                        );
                        *done = true;
                        output.store(true, Ordering::Release);
                    } else if resuming {
                        scope.refresh_enrollment_preparation(memory).unwrap();
                    } else if request.is_some() {
                        scope.prepare_enrollment_metadata(request, memory).unwrap();
                    }
                }
                Ok((binding, work))
            },
            move |work, token, grant| {
                let mut work = work.borrow_mut();
                let Work {
                    scope,
                    memory,
                    owner,
                    done,
                    ..
                } = &mut *work;
                if *done {
                    return Ok(crate::storage::maintenance::collection::scheduler::AttemptOutcome::Complete);
                }
                match with_legacy_enrollment(scope, token, grant, memory, &mut |_, _| Ok(())) {
                    Ok((_, actual)) => {
                        *owner = Some(actual);
                        Ok(crate::storage::maintenance::collection::scheduler::AttemptOutcome::Pending)
                    }
                    Err(
                        FixedControlError::Invalid(Problem::Busy) | FixedControlError::Grant(_),
                    ) if scope.enrollment_pending() => Ok(
                        crate::storage::maintenance::collection::scheduler::AttemptOutcome::Pending,
                    ),
                    Err(error) => panic!("actual source enrollment failed: {error:?}"),
                }
            },
        );
    assert!(seen.load(Ordering::Acquire), "{snapshot:?}");
    assert_eq!(
        snapshot.last_attempt.unwrap().outcome,
        crate::storage::maintenance::collection::scheduler::AttemptOutcome::Complete
    );
    std::fs::remove_dir_all(cleanup).unwrap();
}
#[test]
fn dc_legacy_real_dispatcher_claim_closes_and_aborts_only_staging_scope() {
    struct Work {
        scope: MemoryBox<PreparedLegacyStagingScope>,
        memory: CleanupMemory,
        path: PathBuf,
        owner: Option<LegacySourceOwner>,
        done: bool,
    }
    let target = target();
    let cleanup = target.repository_root.clone();
    let seen = Arc::new(AtomicBool::new(false));
    let output = seen.clone();
    let request_target = target.clone();
    // A legacy target challenge belongs to the retained runtime witness;
    // recapturing it would generate a new challenge on every preparation.
    let mut retained_binding: Option<MemoryBox<PreparedTargetBinding>> = None;
    let snapshot =
        crate::storage::maintenance::collection::scheduler::with_claimed_legacy_confirmation(
            Some(&request_target),
            Arc::new(crate::coordinator::ExecutionDispatcher::default()),
            move |memory, request, parked: Option<MemoryBox<RefCell<Work>>>| {
                let resuming = parked.is_some();
                let work = if let Some(work) = parked {
                    work
                } else {
                    let binding = retained_binding.get_or_insert_with(|| {
                        MemoryBox::new(
                        crate::storage::maintenance::lifecycle::admission::prepare_target_binding(
                            &target, memory,
                        )
                        .unwrap(),
                        memory,
                    )
                    .unwrap()
                    });
                    let path = target.state_root.join("native-staging");
                    let scope =
                        prepare_legacy_staging_scope(&target, binding, &path, memory).unwrap();
                    MemoryBox::new(
                        RefCell::new(Work {
                            scope: MemoryBox::new(scope, memory).unwrap(),
                            memory: memory.clone(),
                            path,
                            owner: None,
                            done: false,
                        }),
                        memory,
                    )
                    .unwrap()
                };
                let binding;
                {
                    let mut work = work.borrow_mut();
                    let Work {
                        scope,
                        memory,
                        path,
                        owner,
                        done,
                    } = &mut *work;
                    binding = crate::storage::maintenance::collection::scheduler::TargetBinding(
                        scope.binding.digest(),
                    );
                    if let Some(owner) = owner.as_ref() {
                        if owner.closed_version().phase() == LegacyPhase::Active {
                            assert!(
                            crate::storage::maintenance::legacy::guard::before_staging_producer(path)
                                .unwrap()
                                .is_some()
                        );
                            *done = true;
                            output.store(true, Ordering::Release);
                        } else {
                            assert!(
                            crate::storage::maintenance::legacy::guard::before_staging_producer(path)
                                .is_err()
                        );
                            scope
                                .prepare_transition(owner, LegacyPhase::Active, memory)
                                .unwrap();
                        }
                    } else if resuming {
                        scope.refresh_enrollment_preparation(memory).unwrap();
                    } else if request.is_some() {
                        scope.prepare_enrollment_metadata(request, memory).unwrap();
                    }
                }
                Ok((binding, work))
            },
            move |work, token, grant| {
                let mut work = work.borrow_mut();
                let Work {
                    scope,
                    memory,
                    owner,
                    done,
                    ..
                } = &mut *work;
                if *done {
                    return Ok(crate::storage::maintenance::collection::scheduler::AttemptOutcome::Complete);
                }
                if let Some(owner) = owner.as_mut() {
                    abort_legacy_staging_preparation(scope, owner, grant, memory).unwrap();
                    return Ok(
                        crate::storage::maintenance::collection::scheduler::AttemptOutcome::Pending,
                    );
                }
                match with_legacy_staging_enrollment(
                    scope,
                    token,
                    grant,
                    memory,
                    &mut |_, _| Ok(()),
                ) {
                    Ok((_, actual)) => {
                        *owner = Some(actual);
                        Ok(crate::storage::maintenance::collection::scheduler::AttemptOutcome::Pending)
                    }
                    Err(
                        FixedControlError::Invalid(Problem::Busy) | FixedControlError::Grant(_),
                    ) if scope.enrollment_pending() => Ok(
                        crate::storage::maintenance::collection::scheduler::AttemptOutcome::Pending,
                    ),
                    Err(error) => panic!("actual staging enrollment failed: {error:?}"),
                }
            },
        );
    assert!(seen.load(Ordering::Acquire), "{snapshot:?}");
    assert_eq!(
        snapshot.last_attempt.unwrap().outcome,
        crate::storage::maintenance::collection::scheduler::AttemptOutcome::Complete
    );
    std::fs::remove_dir_all(cleanup).unwrap();
}

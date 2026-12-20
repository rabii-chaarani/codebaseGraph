mod closed_version_wire;

use super::*;
use crate::storage::locks::{self, FixedControlProblem as Problem, LockMode};
use crate::storage::{
    inventory::default_direct,
    layout::direct::DirectLayout,
    maintenance::{collection::budget::MemoryBox, legacy::guard::LegacyPhase},
};
use std::cell::RefCell;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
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
    exercise_claim(
        |target, binding, memory| {
            let pair = default_direct(target);
            let scope = prepare_legacy_scope(
                target,
                binding,
                LegacyScope::DefaultDirect {
                    pair: &pair,
                    artifact_root: &target.state_root.join("artifacts"),
                },
                true,
                memory,
            )
            .unwrap();
            (scope, pair)
        },
        |scope, pair, owner, memory, resuming, request| {
            let binding = TargetBinding(scope.binding.digest());
            if let Some(owner) = owner {
                verify_rebuild(pair, owner, memory);
                return (binding, true);
            }
            if resuming {
                scope.refresh_enrollment_preparation(memory).unwrap();
            } else if request.is_some() {
                scope.prepare_enrollment_metadata(request, memory).unwrap();
            }
            (binding, false)
        },
        |scope, _, token, grant, memory| {
            let result = with_legacy_enrollment(
                scope,
                super::enrollment_request::confirmed(token),
                grant,
                memory,
                &mut |_, _| Ok(()),
            );
            enrollment(result, || scope.enrollment_pending())
        },
    );
}

fn verify_rebuild(pair: &DirectPair, owner: &LegacySourceOwner, memory: &CleanupMemory) {
    // All codec work and the actual primary rebuild hook run
    // after the previous collector permit has been released.
    let original = owner.closed_version();
    let mut wire = [0; 512];
    original.encode_checkpoint(&mut wire);
    let restored = LegacyClosedVersion::decode_checkpoint(&wire).unwrap();
    assert!(restored.same_job_source(&original));
    assert!(
        crate::storage::maintenance::legacy::guard::before_native_open(&pair.database).is_err()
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
        crate::storage::maintenance::legacy::guard::before_native_open(&pair.database)
            .unwrap()
            .is_some()
    );
}

#[test]
fn dc_legacy_real_dispatcher_claim_closes_and_aborts_only_staging_scope() {
    exercise_claim(
        |target, binding, memory| {
            let path = target.state_root.join("native-staging");
            let scope = prepare_legacy_staging_scope(target, binding, &path, memory).unwrap();
            (MemoryBox::new(scope, memory).unwrap(), path)
        },
        |scope, path, owner, memory, resuming, request| {
            use crate::storage::maintenance::legacy::guard::before_staging_producer;
            let binding = TargetBinding(scope.binding.digest());
            if let Some(owner) = owner {
                if owner.closed_version().phase() == LegacyPhase::Active {
                    assert!(before_staging_producer(path).unwrap().is_some());
                    return (binding, true);
                }
                assert!(before_staging_producer(path).is_err());
                scope
                    .prepare_transition(owner, LegacyPhase::Active, memory)
                    .unwrap();
            } else if resuming {
                scope.refresh_enrollment_preparation(memory).unwrap();
            } else if request.is_some() {
                scope.prepare_enrollment_metadata(request, memory).unwrap();
            }
            (binding, false)
        },
        |scope, owner, token, grant, memory| {
            if let Some(owner) = owner {
                abort_legacy_staging_preparation(scope, owner, grant, memory).unwrap();
                return None;
            }
            let result =
                with_legacy_staging_enrollment(scope, token, grant, memory, &mut |_, _| Ok(()));
            enrollment(result, || scope.enrollment_pending())
        },
    );
}

use crate::storage::maintenance::collection::{
    budget::MutationGrant,
    scheduler::{
        with_claimed_legacy_confirmation, AttemptOutcome, LegacyQuiescenceConfirmation,
        TargetBinding,
    },
};
type Request = Option<(u64, Option<LegacyConfirmationSource>)>;
struct Work<S, T> {
    scope: MemoryBox<S>,
    memory: CleanupMemory,
    location: T,
    owner: Option<LegacySourceOwner>,
    done: bool,
}

fn enrollment(
    result: Result<((), LegacySourceOwner), FixedControlError>,
    pending: impl Fn() -> bool,
) -> Option<LegacySourceOwner> {
    match result {
        Ok((_, owner)) => Some(owner),
        Err(FixedControlError::Invalid(Problem::Busy) | FixedControlError::Grant(_))
            if pending() =>
        {
            None
        }
        Err(error) => panic!("actual enrollment failed: {error:?}"),
    }
}

fn exercise_claim<S: 'static, T: 'static>(
    create: impl Fn(&MaintenanceTarget, &PreparedTargetBinding, &CleanupMemory) -> (MemoryBox<S>, T)
        + Send
        + 'static,
    prepare: impl Fn(
            &mut S,
            &T,
            Option<&LegacySourceOwner>,
            &CleanupMemory,
            bool,
            Request,
        ) -> (TargetBinding, bool)
        + Send
        + 'static,
    claim: impl Fn(
            &mut S,
            Option<&mut LegacySourceOwner>,
            Option<&LegacyQuiescenceConfirmation<'_>>,
            &mut MutationGrant,
            &CleanupMemory,
        ) -> Option<LegacySourceOwner>
        + Send
        + 'static,
) {
    let target = target();
    let request_target = target.clone();
    let seen = Arc::new(AtomicBool::new(false));
    let output = seen.clone();
    // Retain the original challenge for the whole runtime, including retries.
    let mut retained = None;
    let snapshot = with_claimed_legacy_confirmation(
        Some(&request_target),
        Arc::new(crate::coordinator::ExecutionDispatcher::default()),
        move |memory, request, parked: Option<MemoryBox<RefCell<Work<S, T>>>>| {
            let resuming = parked.is_some();
            let work = parked.unwrap_or_else(|| {
                let binding = retained.get_or_insert_with(|| {
                    use crate::storage::maintenance::lifecycle::admission::prepare_target_binding;
                    MemoryBox::new(prepare_target_binding(&target, memory).unwrap(), memory)
                        .unwrap()
                });
                let (scope, location) = create(&target, binding, memory);
                MemoryBox::new(
                    RefCell::new(Work {
                        scope,
                        location,
                        memory: memory.clone(),
                        owner: None,
                        done: false,
                    }),
                    memory,
                )
                .unwrap()
            });
            let binding = {
                let mut current = work.borrow_mut();
                let Work {
                    scope,
                    location,
                    owner,
                    memory,
                    done,
                } = &mut *current;
                let (binding, complete) =
                    prepare(scope, location, owner.as_ref(), memory, resuming, request);
                if complete {
                    *done = true;
                    output.store(true, Ordering::Release);
                }
                binding
            };
            Ok((binding, work))
        },
        move |work, token, grant| {
            let mut current = work.borrow_mut();
            let Work {
                scope,
                memory,
                owner,
                done,
                ..
            } = &mut *current;
            if *done {
                return Ok(AttemptOutcome::Complete);
            }
            if let Some(actual) = claim(scope, owner.as_mut(), token, grant, memory) {
                *owner = Some(actual);
            }
            Ok(AttemptOutcome::Pending)
        },
    );
    assert!(seen.load(Ordering::Acquire), "{snapshot:?}");
    assert_eq!(
        snapshot.last_attempt.unwrap().outcome,
        AttemptOutcome::Complete
    );
    std::fs::remove_dir_all(request_target.repository_root).unwrap();
}

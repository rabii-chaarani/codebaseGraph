use super::*;
fn descriptor() -> BuildDescriptorV2 {
    BuildDescriptorV2 {
        version: 2,
        build_id: "a".repeat(64),
        lifecycle_dir: PathBuf::new(),
        endpoint: String::new(),
        nonce: "b".repeat(64),
        worker_pid: 0,
        guardian_pid: 0,
        proof: ContainmentProof::Pending,
    }
}
#[test]
fn windows_job_name_does_not_expose_or_depend_on_control_nonce() {
    let mut d = descriptor();
    let original = windows_job_name(&d).unwrap();
    assert_eq!(
        original,
        format!("Global\\codebase-graph-v2-{}", d.build_id)
    );
    assert!(!original.contains(&d.nonce));
    d.nonce = "control-capability-must-stay-private".into();
    assert_eq!(windows_job_name(&d).unwrap(), original);
    assert!(!original.contains(&d.nonce));
    d.build_id = "c".repeat(64);
    assert_ne!(windows_job_name(&d).unwrap(), original);
}
#[test]
fn windows_job_name_rejects_malformed_build_identity() {
    for invalid in [
        String::new(),
        "a".repeat(63),
        "a".repeat(65),
        "g".repeat(64),
        format!("{}\\", "a".repeat(63)),
    ] {
        let mut d = descriptor();
        d.build_id = invalid;
        assert!(windows_job_name(&d).is_err());
    }
}

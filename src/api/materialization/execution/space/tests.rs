use super::*;

#[test]
fn separate_scratch_and_shared_output_are_not_double_counted() {
    let paths = [
        ("database", Some(Path::new("db"))),
        ("manifest", Some(Path::new("manifest"))),
        ("staging", Some(Path::new("scratch"))),
    ];
    let previous = [(1, 1, 700), (1, 2, 300)];
    let messages = observations(&paths, Some(&previous), |path| {
        Some(if path == Path::new("scratch") {
            (2, Some(40))
        } else {
            (1, Some(999))
        })
    });
    assert_eq!(messages.len(), 2);
    assert!(messages[0].contains("database+manifest") && messages[0].contains("low space"));
    assert!(messages[1].contains("staging") && messages[1].contains("estimate unknown"));
}

#[test]
fn cold_build_and_inaccessible_mount_cannot_report_zero_demand() {
    let paths = [("database", Some(Path::new("db")))];
    for messages in [
        observations(&paths, None, |_| Some((1, Some(42)))),
        observations(&paths, Some(&[(1, 1, 99)]), |_| None),
    ] {
        assert_eq!(messages.len(), 1);
        assert!(messages[0].contains("previous_output_allocated_bytes=unknown"));
    }
}

#[test]
fn unknown_scratch_probe_preserves_known_low_output_on_same_device() {
    let paths = [
        ("database", Some(Path::new("db"))),
        ("native", Some(Path::new("scratch"))),
    ];
    let messages = observations(&paths, Some(&[(1, 7, 1000)]), |path| {
        Some((1, (path == Path::new("db")).then_some(999)))
    });
    assert!(messages
        .iter()
        .any(|s| s.contains("low space, phase=database")));
    assert!(messages
        .iter()
        .any(|s| s.contains("estimate unknown, phase=native")));
}

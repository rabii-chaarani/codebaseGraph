use super::*;

#[test]
fn io_phase_preserves_the_operating_system_error() {
    let error = std::io::Error::from_raw_os_error(28);
    let message = error.to_string();
    let failure = || search(NativeError::Io(std::io::Error::from_raw_os_error(28)));
    assert_eq!(terminal(failure()), format!("{message} (phase=search)"));
    assert!(matches!(failure().0, NativeError::Io(e) if e.raw_os_error() == Some(28)));
}

#[test]
fn structured_source_error_keeps_its_wire_format() {
    let error = NativeError::SourceChanged {
        path: "file.rs".into(),
    };
    let expected = error.to_string();
    assert_eq!(terminal(staging(error)), expected);
}

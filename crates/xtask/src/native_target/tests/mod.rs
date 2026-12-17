use super::*;

#[test]
fn every_supported_target_round_trips_and_packages_its_payload() {
    for target in NATIVE_TARGETS {
        assert_eq!(NativeTarget::parse(target.as_str()), Ok(target));
        let payload = target.payload_files();
        let package = target.package_files();
        let names: Vec<_> = package.iter().map(|(name, _)| *name).collect();
        assert!(names.starts_with(&payload));
        assert_eq!(
            &names[payload.len()..],
            ["checksums.txt", "install.sh", "install.ps1"]
        );
    }
}

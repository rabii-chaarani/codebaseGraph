use super::*;
#[test]
fn install_flags_consume_values_and_last_value_wins() {
    let args = [
        "--client",
        "all",
        "--scope",
        "user",
        "--scope",
        "local",
        "--name",
        "--verify",
        "--dry-run",
    ]
    .map(String::from);
    let CliAction::Request(CliRequest::InstallMcp { request }) =
        install::parse_mcp_install(&args).unwrap()
    else {
        panic!("install")
    };
    assert_eq!(request.scope, "local");
    assert_eq!(request.name.as_deref(), Some("--verify"));
    assert!(!request.verify);
    assert!(request.dry_run);
}

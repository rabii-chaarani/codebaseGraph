use super::*;
#[test]
fn captured_cli_survives_cargo_replacing_its_output() {
    let root = unique_temp_dir("native-cli-copy-test").unwrap();
    let source = root.join("original");
    fs::write(&source, b"compiler artifact").unwrap();
    let captured = CapturedCli::copy(&source, "captured").unwrap();
    let directory = captured.directory.clone();
    fs::write(source, b"later Cargo output").unwrap();
    assert_eq!(
        fs::read(&captured.executable).unwrap(),
        b"compiler artifact"
    );
    drop(captured);
    assert!(!directory.exists());
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn windows_regressions_precede_the_complete_unfiltered_suite() {
    let commands = commands(NativeTarget::WindowsX86_64, Cohort::All, &[]);
    assert_eq!(commands.len(), 2);
    assert!(commands[0].contains(&"--lib".into()));
    assert!(commands[0].contains(&"--workspace".into()));
    assert!(!commands[0].contains(&"--package".into()));
    assert!(commands[0].contains(&"--".into()));
    assert!(commands[1].contains(&"--workspace".into()));
    assert!(!commands[1].contains(&"--".into()));
    assert!(commands[1].contains(&"--no-fail-fast".into()));
    let unit = super::commands(NativeTarget::WindowsX86_64, Cohort::Unit, &[]);
    assert_eq!(unit.len(), 2);
    assert!(unit[1].contains(&"--lib".into()));
    let inventory = vec![
        json!({"package":"codebase-graph","target":"generation_storage","kind":"test","cohort":"generation"}),
    ];
    let generation = super::commands(NativeTarget::WindowsX86_64, Cohort::Generation, &inventory);
    assert_eq!(generation.len(), 1);
    assert!(generation[0]
        .windows(2)
        .any(|pair| pair == ["--package", "codebase-graph"]));
    assert!(generation[0]
        .windows(2)
        .any(|pair| pair == ["--test", "generation_storage"]));
    assert!(!generation[0].contains(&"--features".into()));
    assert!(!generation[0].iter().any(|s| s.contains("k-wiki")));
}
#[test]
fn partitions_every_test_target_and_keeps_new_integration_targets() {
    let metadata = json!({"workspace_members":["root","wiki"],"packages":[
            {"id":"root","name":"codebase-graph","targets":[
                {"name":"codebase_graph","kind":["lib"],"test":true,"doctest":true},
                {"name":"codebase-graph","kind":["bin"],"test":true,"doctest":false},
                {"name":"generation_storage","kind":["test"],"test":true,"doctest":false},
                {"name":"future_test","kind":["test"],"test":true,"doctest":false}]},
            {"id":"wiki","name":"k-wiki","targets":[
                {"name":"generation_storage","kind":["test"],"test":true,"doctest":false}]}]});
    let inventory = inventory(&metadata).unwrap();
    assert_eq!(inventory.len(), 6);
    assert_eq!(
        inventory
            .iter()
            .filter(|x| x["cohort"] == "generation")
            .count(),
        1
    );
    let selected = commands(NativeTarget::MacosArm64, Cohort::Integration, &inventory);
    assert_eq!(selected.len(), 3);
    assert!(selected[0].contains(&"future_test".into()));
    assert!(!selected[0].contains(&"generation_storage".into()));
    assert!(selected[1].contains(&"generation_storage".into()));
    assert!(selected[2].contains(&"--doc".into()));
    assert!(Cohort::parse("invalid").is_err());
}
#[test]
fn inventory_keeps_library_and_doctest_and_excludes_nonmembers() {
    let data = json!({"workspace_members":["member"],"packages":[{"id":"external"},{"id":"member","name":"lib","targets":[{"name":"lib","kind":["lib"],"test":true,"doctest":true}]}]});
    let rows = super::inventory::inventory(&data).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["cohort"], "unit");
    assert_eq!(rows[1]["kind"], "doctest");
}
#[test]
fn only_first_shard_runs_preflight_and_doctests() {
    let commands = vec![vec!["--doc".into()], vec!["--".into(), "filter".into()]];
    for (part, expected) in [(1, commands.clone()), (2, vec![])] {
        let shard = Shard { part, total: 2 };
        let path = Path::new("unused");
        assert_eq!(
            plan::build(Some(shard), &commands, path, path).unwrap(),
            expected
        );
    }
}

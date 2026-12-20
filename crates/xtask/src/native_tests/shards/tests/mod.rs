use super::*;
use std::collections::BTreeSet;
use std::{env, process::Command};
#[test]
fn selected_exact_filters_execute_the_expected_real_harness_cases() {
    let cases = [
        "tests::native_target_contract_maps_names_and_binaries",
        "tests::release_identity_validation_is_strict",
    ];
    let listing = cases
        .iter()
        .map(|s| format!("{s}: test\n"))
        .collect::<String>();
    let (_, commands) = Shard::parse("1/1")
        .unwrap()
        .commands(&["test".into()], &listing)
        .unwrap();
    let command = &commands[0];
    let split = command.iter().position(|a| a == "--").unwrap();
    let result = Command::new(env::current_exe().unwrap())
        .args(&command[split + 1..])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert!(
        result.status.success(),
        "{stdout}\n{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(stdout.contains("2 passed; 0 failed"), "{stdout}");
}
#[test]
fn shards_cover_every_listed_case_once_and_bound_windows_arguments() {
    let names: BTreeSet<_> = (0..900)
        .map(|i| {
            format!(
                "storage::maintenance_{}::a_long_fixture_name_{i:04}",
                "case".repeat(12)
            )
        })
        .collect();
    let listing = names
        .iter()
        .map(|n| format!("{n}: test\n"))
        .collect::<String>();
    let base = vec!["test".into(), "--workspace".into(), "--lib".into()];
    let mut seen = BTreeSet::new();
    for part in 1..=3 {
        let (selected, commands) = Shard { part, total: 3 }.commands(&base, &listing).unwrap();
        assert!(commands.len() > 1);
        let actual: Vec<_> = commands
            .iter()
            .flat_map(|c| {
                c[c.iter().position(|s| s == "--exact").unwrap() + 1..]
                    .iter()
                    .cloned()
            })
            .collect();
        assert_eq!(actual, selected);
        for command in commands {
            assert!(
                command
                    .iter()
                    .map(|s| s.encode_utf16().count() + 3)
                    .sum::<usize>()
                    <= ARGUMENT_UNITS
            );
        }
        for name in selected {
            assert!(seen.insert(name));
        }
    }
    assert_eq!(seen, names);
    assert!(Shard::parse("0/3").is_err());
    assert!(Shard::parse("4/3").is_err());
    assert!(Shard::parse("1/17").is_err());
    assert!(Shard::parse("1/3/4").is_err());
}
#[test]
fn empty_shard_never_runs_an_unfiltered_suite() {
    let (selected, commands) = Shard::parse("1/3")
        .unwrap()
        .commands(&["test".into()], "0 tests, 0 benchmarks\n")
        .unwrap();
    assert!(selected.is_empty());
    assert!(commands.is_empty());
}
#[test]
fn utf16_budget_counts_surrogate_pairs_and_rejects_oversized_filters() {
    assert_eq!(argument_units("🔍"), 5);
    let name = "🔍".repeat(ARGUMENT_UNITS / 2);
    assert!(Shard::parse("1/1")
        .unwrap()
        .commands(&[], &format!("{name}: test"))
        .is_err());
}

#[test]
fn long_collector_runs_away_from_preflight_and_other_expensive_tests() {
    let mut cases = include_str!("../windows.txt")
        .lines()
        .take(6)
        .map(|l| l.split_whitespace().nth(2).unwrap())
        .collect::<Vec<_>>();
    let heavy = cases[0];
    cases.push("unknown");
    let listing = |names: &[&str]| {
        names
            .iter()
            .map(|s| format!("{s}: test\n"))
            .collect::<String>()
    };
    let mut seen = BTreeSet::new();
    for part in 1..=4 {
        let shard = Shard { part, total: 4 };
        let base = ["--lib".into(), "--bins".into(), "--examples".into()];
        let selected = shard.commands(&base, &listing(&cases)).unwrap().0;
        cases.reverse();
        assert_eq!(selected, shard.commands(&base, &listing(&cases)).unwrap().0);
        if selected.iter().any(|s| s == heavy) {
            assert_ne!(part, 1);
            assert_eq!(selected.len(), 1);
        }
        for name in selected {
            assert!(seen.insert(name));
        }
    }
    assert_eq!(seen.len(), cases.len());
}

mod replay;

use super::{Cohort, Value};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn selected(
    selected: Cohort,
    inventory: &[Value],
    base: Vec<String>,
) -> Vec<Vec<String>> {
    let mut commands = Vec::new();
    for (package, tests) in groups(selected, inventory) {
        let mut command: Vec<String> = base
            .iter()
            .filter(|s| *s != "--workspace")
            .cloned()
            .collect();
        command.extend(["--package".into(), package]);
        for test in tests {
            command.extend(["--test".into(), test]);
        }
        commands.push(command);
    }
    if selected == Cohort::Integration {
        let mut command = base;
        command.push("--doc".into());
        commands.push(command);
    }
    commands
}

fn groups(selected: Cohort, inventory: &[Value]) -> BTreeMap<String, BTreeSet<String>> {
    let mut packages: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for entry in inventory
        .iter()
        .filter(|e| e["cohort"] == selected.name() && e["kind"] == "test")
    {
        packages
            .entry(entry["package"].as_str().unwrap().into())
            .or_default()
            .insert(entry["target"].as_str().unwrap().into());
    }
    packages
}

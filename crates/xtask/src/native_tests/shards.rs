use super::*;

// Keep Cargo plus the forwarded harness arguments well below Windows' 32 KiB
// command-line ceiling, including Cargo's executable/path/environment options.
const ARGUMENT_UNITS: usize = 8 * 1024;

#[derive(Clone, Copy)]
pub(super) struct Shard {
    pub(super) part: usize,
    pub(super) total: usize,
}
mod balance;
mod selection;
fn argument_units(value: &str) -> usize {
    value.encode_utf16().count() + 3
}
fn chunks(base: &[String], names: &[String]) -> Result<Vec<Vec<String>>, String> {
    let mut prefix = base.to_vec();
    prefix.extend(["--no-fail-fast", "--", "--exact"].map(str::to_owned));
    let initial: usize = prefix.iter().map(|s| argument_units(s)).sum();
    let mut units = initial;
    let mut command = prefix.clone();
    let mut commands = Vec::new();
    for name in names {
        let next = argument_units(name);
        if initial + next > ARGUMENT_UNITS {
            return Err("native test name exceeds the command argument budget".into());
        }
        if units + next > ARGUMENT_UNITS {
            commands.push(command);
            command = prefix.clone();
            units = initial;
        }
        command.push(name.clone());
        units += next;
    }
    // An empty selection must execute nothing; an empty harness filter
    // would silently run the entire suite on every shard.
    if command.len() > prefix.len() {
        commands.push(command);
    }
    Ok(commands)
}
#[cfg(test)]
mod tests;

use super::super::graph::MetadataOutputOptions;
use super::response::{output_format, write_metadata};
use crate::api::{CodebaseGraphApi, OperationInvocation, RepoSelector};
use serde_json::{Map, Value};
use std::io::Write;

pub(super) fn run(command: &str, args: &[String], stdout: &mut impl Write) -> Result<(), String> {
    let (id, usage) = operation(command)?;
    let (request, output) = parse(id, args)?;
    if output.help {
        return writeln!(stdout, "codebase-graph {command} {usage}\n  [--repo-root <path>] [--config <path>] [--format json|block] [--json] [--pretty]")
            .map_err(|error| error.to_string());
    }
    let response = CodebaseGraphApi::new()
        .execute_invocation(id, &request)
        .map_err(|error| error.message)?;
    write_metadata(stdout, &response.payload, &output)
}

fn operation(command: &str) -> Result<(&'static str, &'static str), String> {
    Ok(match command {
        "check-health" => ("health", ""),
        "schema" => ("schema", ""),
        "query-helpers" => ("query-helpers", ""),
        "syntax" => ("syntax", "(<language> | --language <language>)"),
        "codebase-search" => ("search", "[<query> | --query <text>] [--kind <kind>] [--label <text>] [--path <path>] [--limit <n>]"),
        "codebase-context" => ("context", "(--node-id <json> [--relation current|parent|ancestors|children|siblings] | --path <path> --byte <offset>) [--limit <n>]"),
        "graph-query" => ("query", "--language <language> --query <pattern> [--path <path>] [--limit <n>]"),
        _ => return Err(super::unknown_command(command)),
    })
}

fn parse(
    id: &str,
    args: &[String],
) -> Result<(OperationInvocation, MetadataOutputOptions), String> {
    let mut repo = RepoSelector::default();
    let mut fields = Map::new();
    let mut output = Vec::new();
    let mut iter = args.iter().map(String::as_str);
    while let Some(arg) = iter.next() {
        match arg {
            "--json" | "--pretty" | "--help" | "-h" => output.push(arg.into()),
            "--format" | "--output-format" => {
                output.extend([arg.into(), value(&mut iter, arg)?.into()])
            }
            "--repo-root" | "--config" => {
                let path = value(&mut iter, arg)?;
                set_path(&mut repo, arg, path);
            }
            _ => field(id, arg, &mut iter, &mut fields)?,
        }
    }
    let output = MetadataOutputOptions::parse(&output, id)?;
    let request = OperationInvocation {
        repo,
        arguments: Value::Object(fields),
        output_format: output_format(output.format == "json"),
    };
    Ok((request, output))
}

fn set_path(repo: &mut RepoSelector, flag: &str, path: &str) {
    if flag == "--repo-root" {
        repo.repo_root = Some(path.into());
    } else {
        repo.config_path = Some(path.into());
    }
}

fn value<'a>(iter: &mut impl Iterator<Item = &'a str>, flag: &str) -> Result<&'a str, String> {
    iter.next()
        .filter(|v| !v.starts_with("--") && *v != "-h")
        .ok_or_else(|| format!("{flag} requires a value"))
}

fn field<'a>(
    id: &str,
    arg: &'a str,
    iter: &mut impl Iterator<Item = &'a str>,
    fields: &mut Map<String, Value>,
) -> Result<(), String> {
    let (key, raw) = match (id, arg) {
        ("search", text) if !text.starts_with('-') => ("query", text),
        ("syntax", text) if !text.starts_with('-') => ("language", text),
        (_, option) if option.contains('=') => literal(id, option)?,
        (_, flag) if supported(id, flag) => (&flag[2..], value(iter, flag)?),
        _ => return Err(format!("unknown {id} option: {arg}")),
    };
    let (name, data) = typed_value(key, raw)?;
    if fields.insert(name.into(), data).is_some() {
        return Err(format!("duplicate {id} option: {key}"));
    }
    Ok(())
}

fn literal<'a>(id: &str, option: &'a str) -> Result<(&'a str, &'a str), String> {
    option
        .split_once('=')
        .filter(|(key, _)| supported(id, key))
        .map(|(key, text)| (&key[2..], text))
        .ok_or_else(|| format!("unknown {id} option: {option}"))
}
fn typed_value<'a>(key: &'a str, raw: &str) -> Result<(&'a str, Value), String> {
    Ok(match key {
        "node-id" => (
            "node_id",
            serde_json::from_str(raw).map_err(|e| format!("--node-id requires JSON: {e}"))?,
        ),
        "byte" | "limit" => (
            key,
            Value::from(
                raw.parse::<u64>()
                    .map_err(|e| format!("--{key} requires an integer: {e}"))?,
            ),
        ),
        _ => (key, Value::from(raw)),
    })
}

fn supported(id: &str, flag: &str) -> bool {
    match id {
        "syntax" => flag == "--language",
        "search" => matches!(
            flag,
            "--query" | "--kind" | "--path" | "--label" | "--limit"
        ),
        "context" => matches!(
            flag,
            "--node-id" | "--relation" | "--path" | "--byte" | "--limit"
        ),
        "query" => matches!(flag, "--language" | "--query" | "--path" | "--limit"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_describes_native_queries_without_legacy_options() {
        let mut output = Vec::new();
        run("graph-query", &["--help".into()], &mut output).unwrap();
        let help = String::from_utf8(output).unwrap();
        assert!(help.contains("--language") && help.contains("--query"));
        assert!(!help.contains("Cypher") && !help.contains("--parameters"));
    }

    #[test]
    fn rejects_retired_and_ambiguous_inputs_before_dispatch() {
        for (command, args) in [
            ("codebase-architecture-queries", "--help"),
            ("codebase-search", "--profile brief --help"),
            ("codebase-context", "--layer syntax --help"),
            ("graph-query", "MATCH --help"),
            ("schema", "--db example --help"),
            ("codebase-search", "x --query y --help"),
            ("codebase-context", "--node-id malformed --help"),
            ("codebase-search", "--kind --profile --help"),
        ] {
            let values: Vec<_> = args.split_whitespace().map(String::from).collect();
            assert!(run(command, &values, &mut Vec::new()).is_err(), "{args}");
        }
    }

    #[test]
    fn syntax_parser_retains_search_values_and_rejects_legacy_aliases() {
        let args = ["needle", "--limit", "7", "--json"].map(str::to_owned);
        let (request, options) = parse("search", &args).unwrap();
        assert_eq!(
            request.arguments,
            serde_json::json!({"query":"needle","limit":7})
        );
        assert_eq!(request.output_format, crate::api::OutputFormat::Typed);
        assert_eq!(options.format, "json");
    }
    #[test]
    fn rejects_missing_values() {
        for (id, flags, expected) in [
            (
                "search",
                vec!["--format", "--json"],
                "--format requires a value",
            ),
            (
                "search",
                vec!["--repo-root"],
                "--repo-root requires a value",
            ),
        ] {
            assert_rejected(id, flags, expected);
        }
    }
    #[test]
    fn rejects_retired_aliases() {
        for (id, flags, expected) in [
            (
                "search",
                vec!["--source-root"],
                "unknown search option: --source-root",
            ),
            (
                "health",
                vec!["--source-root"],
                "unknown health option: --source-root",
            ),
            (
                "health",
                vec!["--confirm-legacy-quiescence=true"],
                "unknown health option: --confirm-legacy-quiescence=true",
            ),
        ] {
            assert_rejected(id, flags, expected);
        }
    }
    fn assert_rejected(id: &str, flags: Vec<&str>, expected: &str) {
        let flags = flags.into_iter().map(str::to_owned).collect::<Vec<_>>();
        assert_eq!(parse(id, &flags).unwrap_err(), expected);
    }
}

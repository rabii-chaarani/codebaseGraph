use super::*;
pub(in crate::adapters::cli) fn verify_migration(
    descriptor: &serde_json::Value,
) -> Result<(), String> {
    let mut command = descriptor_command(descriptor).ok_or("Invalid migration command")?;
    command.extend(["--refresh-policy".into(), "off".into()]);
    let probe = stdio::payload("")
        .lines()
        .take(3)
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let output = process::run(&command, &probe).map_err(|e| e.to_string())?;
    let replies = stdio::parse_stdio_json_lines(&output.stdout);
    let checks = stdio_checks(&replies);
    if output.status.success() && checks["initialize"] && checks["tools_list"] {
        Ok(())
    } else {
        Err(format!(
            "Could not verify stdio tool catalog: {}",
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}

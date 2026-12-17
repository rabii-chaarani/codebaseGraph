mod state;
use super::*;
pub(in crate::adapters::mcp::daemon) use state::systemd_state;
pub(in crate::adapters::mcp::daemon) fn inspect_systemd(
    spec: &McpDaemonSpec,
    status: &mut PlatformServiceStatus,
) {
    let Some(systemctl) = executable_in_path("systemctl") else {
        status.query_error =
            Some("platform service manager executable systemctl is unavailable".to_string());
        return;
    };
    let unit = format!("{}.service", spec.service_id);
    let args = query_args(&unit);
    match run_output_bounded(&systemctl, &args, STOP_TIMEOUT) {
        Ok(output) if output.status.success() => {
            parse_systemd_status(&String::from_utf8_lossy(&output.stdout), status);
        }
        Ok(output) if service_not_loaded(&output) => {
            status.loaded = Some(false);
            status.state = "not_loaded".to_string();
        }
        Ok(output) => status.query_error = Some(command_failure(&systemctl, &output)),
        Err(error) => status.query_error = Some(error),
    }
}

fn query_args(unit: &str) -> [&str; 10] {
    [
        "--user",
        "show",
        unit,
        "--property=LoadState",
        "--property=ActiveState",
        "--property=SubState",
        "--property=MainPID",
        "--property=ExecMainStatus",
        "--property=Result",
        "--no-pager",
    ]
}
pub(in crate::adapters::mcp::daemon) fn parse_systemd_status(
    output: &str,
    status: &mut PlatformServiceStatus,
) {
    let values = output
        .lines()
        .filter_map(|line| line.split_once('='))
        .collect::<std::collections::BTreeMap<_, _>>();
    let load_state = values.get("LoadState").copied();
    let active_state = values.get("ActiveState").copied();
    let sub_state = values.get("SubState").copied();
    let result = values
        .get("Result")
        .copied()
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    status.loaded = load_state.map(|value| value != "not-found");
    status.manager_state = match (active_state, sub_state) {
        (Some(active), Some(sub)) => Some(format!("{active}/{sub}")),
        (Some(active), None) => Some(active.to_string()),
        _ => None,
    };
    execution(status, &values);
    status.state = systemd_state(load_state, active_state, result.as_deref()).to_string();
    status.result = result;
}
fn execution(status: &mut PlatformServiceStatus, values: &std::collections::BTreeMap<&str, &str>) {
    status.pid = values
        .get("MainPID")
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|pid| *pid != 0);
    status.last_exit_code = values
        .get("ExecMainStatus")
        .and_then(|value| value.parse::<i32>().ok());
}

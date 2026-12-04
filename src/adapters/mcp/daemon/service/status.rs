use super::commands::{
    command_failure, executable_in_path, run_output_bounded, service_not_loaded,
};
use super::effective_user_id;
use crate::adapters::mcp::daemon::config::McpDaemonSpec;
use crate::adapters::mcp::daemon::STOP_TIMEOUT;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub(in crate::adapters::mcp::daemon) struct PlatformServiceStatus {
    manager: &'static str,
    pub(in crate::adapters::mcp::daemon) manifest_present: bool,
    pub(in crate::adapters::mcp::daemon) manifest_current: bool,
    pub(in crate::adapters::mcp::daemon) loaded: Option<bool>,
    pub(in crate::adapters::mcp::daemon) state: String,
    pub(in crate::adapters::mcp::daemon) manager_state: Option<String>,
    pub(in crate::adapters::mcp::daemon) pid: Option<u32>,
    pub(in crate::adapters::mcp::daemon) last_exit_code: Option<i32>,
    pub(in crate::adapters::mcp::daemon) result: Option<String>,
    pub(in crate::adapters::mcp::daemon) query_error: Option<String>,
}

impl PlatformServiceStatus {
    pub(in crate::adapters::mcp::daemon) fn new(
        manager: &'static str,
        manifest_present: bool,
        manifest_current: bool,
    ) -> Self {
        Self {
            manager,
            manifest_present,
            manifest_current,
            loaded: None,
            state: "unknown".to_string(),
            manager_state: None,
            pid: None,
            last_exit_code: None,
            result: None,
            query_error: None,
        }
    }
}

pub(in crate::adapters::mcp::daemon) fn inspect_launchd(
    spec: &McpDaemonSpec,
    status: &mut PlatformServiceStatus,
) {
    let Some(launchctl) = executable_in_path("launchctl") else {
        status.query_error =
            Some("platform service manager executable launchctl is unavailable".to_string());
        return;
    };
    let target = format!("gui/{}/{}", effective_user_id(), spec.service_id);
    match run_output_bounded(&launchctl, &["print", &target], STOP_TIMEOUT) {
        Ok(output) if output.status.success() => {
            status.loaded = Some(true);
            parse_launchd_status(&String::from_utf8_lossy(&output.stdout), status);
        }
        Ok(output) if service_not_loaded(&output) => {
            status.loaded = Some(false);
            status.state = "not_loaded".to_string();
        }
        Ok(output) => status.query_error = Some(command_failure(&launchctl, &output)),
        Err(error) => status.query_error = Some(error),
    }
}

pub(in crate::adapters::mcp::daemon) fn parse_launchd_status(
    output: &str,
    status: &mut PlatformServiceStatus,
) {
    for line in output.lines().map(str::trim) {
        if let Some(value) = line.strip_prefix("state = ") {
            if status.manager_state.is_none() {
                status.manager_state = Some(value.to_string());
            }
        } else if let Some(value) = line.strip_prefix("pid = ") {
            if status.pid.is_none() {
                status.pid = value.parse::<u32>().ok();
            }
        } else if let Some(value) = line.strip_prefix("last exit code = ") {
            if status.last_exit_code.is_none() {
                status.last_exit_code = value.parse::<i32>().ok();
            }
        } else if let Some(value) = line.strip_prefix("last terminating signal = ") {
            if status.result.is_none() {
                status.result = Some(value.to_string());
            }
        }
    }
    status.state = match status.manager_state.as_deref() {
        Some("running") => "running",
        Some("not running")
            if status.last_exit_code.is_some_and(|code| code != 0) || status.result.is_some() =>
        {
            "failed"
        }
        Some("not running") => "stopped",
        Some(_) | None => "unknown",
    }
    .to_string();
}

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
    let args = [
        "--user",
        "show",
        unit.as_str(),
        "--property=LoadState",
        "--property=ActiveState",
        "--property=SubState",
        "--property=MainPID",
        "--property=ExecMainStatus",
        "--property=Result",
        "--no-pager",
    ];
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
    status.pid = values
        .get("MainPID")
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|pid| *pid != 0);
    status.last_exit_code = values
        .get("ExecMainStatus")
        .and_then(|value| value.parse::<i32>().ok());
    status.result = result.clone();
    status.state = if load_state == Some("not-found") {
        "not_loaded"
    } else if active_state == Some("active") {
        "running"
    } else if active_state == Some("failed")
        || result.as_deref().is_some_and(|value| value != "success")
    {
        "failed"
    } else if active_state == Some("inactive") {
        "stopped"
    } else {
        "unknown"
    }
    .to_string();
}

pub(in crate::adapters::mcp::daemon) fn inspect_task_scheduler(
    spec: &McpDaemonSpec,
    status: &mut PlatformServiceStatus,
) {
    let Some(schtasks) = executable_in_path("schtasks.exe") else {
        status.query_error =
            Some("platform service manager executable schtasks.exe is unavailable".to_string());
        return;
    };
    match run_output_bounded(
        &schtasks,
        &["/Query", "/TN", &spec.service_id, "/XML"],
        STOP_TIMEOUT,
    ) {
        Ok(output) if output.status.success() => {
            status.loaded = Some(true);
        }
        Ok(output) if service_not_loaded(&output) => {
            status.loaded = Some(false);
            status.state = "not_loaded".to_string();
        }
        Ok(output) => status.query_error = Some(command_failure(&schtasks, &output)),
        Err(error) => status.query_error = Some(error),
    }
}

use super::*;
pub(super) fn parse_field(line: &str, status: &mut PlatformServiceStatus) {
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

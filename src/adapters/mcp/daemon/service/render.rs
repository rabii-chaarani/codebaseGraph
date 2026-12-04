use crate::adapters::mcp::daemon::config::McpDaemonSpec;

pub(in crate::adapters::mcp::daemon) fn render_launchd(spec: &McpDaemonSpec) -> String {
    let mut args = vec![spec.executable.to_string_lossy().to_string()];
    args.extend(spec.launch_args());
    let arguments = args
        .iter()
        .map(|arg| format!("    <string>{}</string>", xml_escape(arg)))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n  <key>Label</key><string>{}</string>\n  <key>ProgramArguments</key>\n  <array>\n{}\n  </array>\n  <key>RunAtLoad</key><true/>\n  <key>ProcessType</key><string>Background</string>\n  <key>KeepAlive</key><true/>\n  <key>ThrottleInterval</key><integer>10</integer>\n  <key>Sockets</key>\n  <dict>\n    <key>mcp-http</key>\n    <dict>\n      <key>SockNodeName</key><string>127.0.0.1</string>\n      <key>SockServiceName</key><integer>{}</integer>\n      <key>SockFamily</key><string>IPv4</string>\n      <key>SockType</key><string>stream</string>\n      <key>SockProtocol</key><string>TCP</string>\n    </dict>\n  </dict>\n</dict>\n</plist>\n",
        xml_escape(&spec.service_id), arguments, spec.port
    )
}

pub(in crate::adapters::mcp::daemon) fn render_systemd(spec: &McpDaemonSpec) -> String {
    let command = std::iter::once(spec.executable.to_string_lossy().to_string())
        .chain(spec.launch_args())
        .map(|arg| systemd_quote(&arg))
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "[Unit]\nDescription=CodebaseGraph MCP daemon for {}\n\n[Service]\nType=simple\nExecStart={}\nRestart=always\nRestartSec=10\nTimeoutStopSec=5s\nKillMode=control-group\n\n[Install]\nWantedBy=default.target\n",
        spec.repository_fingerprint, command
    )
}

pub(in crate::adapters::mcp::daemon) fn render_task_scheduler(spec: &McpDaemonSpec) -> String {
    let arguments = spec
        .launch_args()
        .iter()
        .map(|arg| windows_quote(arg))
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\n<Task version=\"1.4\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\n  <Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy><RestartOnFailure><Interval>PT1M</Interval><Count>255</Count></RestartOnFailure></Settings>\n  <Triggers><LogonTrigger><Enabled>true</Enabled></LogonTrigger></Triggers>\n  <Actions Context=\"Author\"><Exec><Command>{}</Command><Arguments>{}</Arguments></Exec></Actions>\n</Task>\n",
        xml_escape(&spec.executable.to_string_lossy()),
        xml_escape(&arguments)
    )
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn systemd_quote(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn windows_quote(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\\\""))
}

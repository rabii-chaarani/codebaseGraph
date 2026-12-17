use super::*;
pub(super) fn bind(d: &mut BuildDescriptorV2) -> Result<TcpListener, String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(err)?;
    listener.set_nonblocking(true).map_err(err)?;
    d.endpoint = listener.local_addr().map_err(err)?.to_string();
    d.guardian_pid = std::process::id();
    Ok(listener)
}

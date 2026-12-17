use super::*;
pub(super) fn connect(endpoint: &str) -> Result<TcpStream, String> {
    let addr: std::net::SocketAddr = endpoint.parse().map_err(err)?;
    if !addr.ip().is_loopback() {
        return Err("guardian endpoint must be loopback".into());
    }
    let stream = TcpStream::connect_timeout(&addr, Duration::from_millis(250)).map_err(err)?;
    stream
        .set_read_timeout(Some(Duration::from_millis(250)))
        .map_err(err)?;
    stream
        .set_write_timeout(Some(Duration::from_millis(250)))
        .map_err(err)?;
    Ok(stream)
}

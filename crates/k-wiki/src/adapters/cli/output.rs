use super::*;
pub fn run<W, E, F>(
    args: &[String],
    stdout: &mut W,
    stderr: &mut E,
    mut dispatch: F,
) -> Result<i32, String>
where
    W: Write,
    E: Write,
    F: FnMut(CliRequest) -> Result<TransportPayload, TransportError>,
{
    match parse_args(args)? {
        CliAction::Help => line(stdout, HELP_TEXT),
        CliAction::Version => line(stdout, concat!("k-wiki ", env!("CARGO_PKG_VERSION"))),
        CliAction::Request(request) => {
            let machine_readable = matches!(
                &request,
                CliRequest::Validate { json: true, .. } | CliRequest::InstallMcp { .. }
            );
            match dispatch(request) {
                Ok(payload) => render::success(stdout, payload, machine_readable),
                Err(error) => render::failure(stderr, error, machine_readable),
            }
        }
    }
}

fn line(stdout: &mut impl Write, value: &str) -> Result<i32, String> {
    writeln!(stdout, "{value}").map_err(|error| error.to_string())?;
    Ok(0)
}
mod render;

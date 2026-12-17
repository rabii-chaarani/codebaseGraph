use super::*;
pub(super) fn dispatch_cli(request: CliRequest) -> Result<TransportPayload, TransportError> {
    match request {
        CliRequest::Install { repo_root } => initialize(repo_root),
        CliRequest::InstallMcp { request } => register(request),
        CliRequest::Validate {
            bundle, profile, ..
        } => validate(bundle, profile),
        CliRequest::Build {
            bundle,
            out,
            base_url,
        } => build(bundle, out, base_url),
        CliRequest::Serve { bundle, options } => serve(bundle, options),
        CliRequest::Inspect { bundle, concept_id } => inspect(bundle, concept_id),
        CliRequest::CheckLinks { bundle, .. } => check_links(bundle),
    }
}

use super::*;
pub(super) fn run_mcp(args: &[String]) {
    let bundle = match args.get(1) {
        Some(path) if args.len() == 2 => PathBuf::from(path),
        None => PathBuf::from("."),
        _ => {
            eprintln!("usage: k-wiki mcp [bundle]");
            std::process::exit(2);
        }
    };
    if let Err(error) = serve_mcp(&bundle) {
        eprintln!("{}: {}", error.code, error.message);
        std::process::exit(1);
    }
}

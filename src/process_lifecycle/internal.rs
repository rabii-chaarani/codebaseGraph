use super::*;
pub(crate) fn run_internal(args: &[String]) -> Result<Option<()>, String> {
    match args.first().map(String::as_str) {
        Some("build-guardian-v2") => {
            if args.len() != 2 {
                return Err("guardian v2 requires exactly one launch path".into());
            }
            run_guardian(Path::new(&args[1]))?;
            Ok(Some(()))
        }
        Some("contained-exec-v2") => {
            if args.len() != 2 {
                return Err("contained exec v2 requires exactly one launch path".into());
            }
            platform::run_exec(Path::new(&args[1]))?;
            Ok(Some(()))
        }
        _ => Ok(None),
    }
}

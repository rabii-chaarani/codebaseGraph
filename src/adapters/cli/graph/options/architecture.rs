use super::*;
impl ArchitectureQueryOptions {
    pub(in crate::adapters::cli) fn parse(args: &[String]) -> Result<Self, String> {
        let mut metadata_args = Vec::new();
        let mut group = None;
        let mut index = 0;
        while index < args.len() {
            match args[index].as_str() {
                "--group" => {
                    let value = args
                        .get(index + 1)
                        .ok_or_else(|| "--group requires a group name".to_string())?;
                    group = Some(value.clone());
                    index += 2;
                }
                _ => {
                    metadata_args.push(args[index].clone());
                    index += 1;
                }
            }
        }
        Ok(Self {
            output: MetadataOutputOptions::parse(&metadata_args, "codebase-architecture-queries")?,
            group,
        })
    }
}

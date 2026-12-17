use super::*;
impl GraphQueryOptions {
    pub(crate) fn parse(args: &[String]) -> Result<Self, String> {
        let mut options = Self {
            limit: 100,
            ..Self::default()
        };
        let mut paths = Paths::default();
        let mut statement = None;
        let mut index = 0;
        while index < args.len() {
            if paths.consume(args, index)? {
                index += 2;
                continue;
            }
            index += options.consume(args, index, &mut statement)?;
        }
        if !options.help {
            options.statement = statement.unwrap_or_default();
        }
        options.repo_root = paths.root;
        options.config = paths.config;
        options.db = paths.db;
        options.manifest = paths.manifest;
        Ok(options)
    }
}
pub(super) fn unknown(other: &str) -> String {
    format!(
        "unknown graph-query option: {other}\n\n{}",
        graph_query_help()
    )
}

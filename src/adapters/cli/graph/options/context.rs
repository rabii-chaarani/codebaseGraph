use super::*;
impl GraphContextOptions {
    pub(in crate::adapters::cli) fn parse(args: &[String]) -> Result<Self, String> {
        let mut search_args = Vec::new();
        let mut node_id = None;
        let mut node_type = None;
        let mut index = 0;
        while index < args.len() {
            let name = args[index].as_str();
            let field = match name {
                "--node-id" => &mut node_id,
                "--node-type" => &mut node_type,
                other => {
                    search_args.push(other.to_string());
                    index += 1;
                    continue;
                }
            };
            *field = Some(required_arg(args, index, name)?.to_owned());
            index += 2;
        }
        Self::finish(&search_args, node_id, node_type)
    }
    fn finish(
        search_args: &[String],
        node_id: Option<String>,
        node_type: Option<String>,
    ) -> Result<Self, String> {
        let mut search = GraphSearchOptions::parse(search_args)?;
        if node_id.is_some() && node_type.is_some() {
            search.request.query.clear();
        }
        Ok(Self {
            search,
            node_id,
            node_type,
        })
    }
}

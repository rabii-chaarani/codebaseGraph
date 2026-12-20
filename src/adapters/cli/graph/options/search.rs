use super::*;
impl GraphSearchOptions {
    pub(crate) fn parse(args: &[String]) -> Result<Self, String> {
        let mut query = None;
        let mut options = Self::defaults();
        let mut output_args = Vec::new();
        let mut index = 0;
        while index < args.len() {
            if let Some(step) = search_output::collect(args, index, &mut output_args) {
                index += step;
                continue;
            }
            if options.apply_value(args, index)? {
                index += 2;
                continue;
            }
            index += compatibility::consume(args, index, &mut query)?;
        }
        options.output = MetadataOutputOptions::parse(&output_args, "codebase-search")?;
        if !options.output.help {
            options.request.query = query.unwrap_or_default();
        }
        if options.output.format == "json" {
            options.request.output_format = crate::api::OutputFormat::Typed;
        }
        Ok(options)
    }
    fn defaults() -> Self {
        Self {
            request: crate::api::SearchRequest {
                query: String::new(),
                layer: "semantic".into(),
                limit: 3,
                profile: "brief".into(),
                budget: 600,
                context_limit: 3,
                max_depth: None,
                detail: "standard".into(),
                repo: RepoSelector::default(),
                output_format: crate::api::OutputFormat::Block,
            },
            output: MetadataOutputOptions::block(),
        }
    }
}

use super::*;
impl SyntaxCatalogOptions {
    pub(in crate::adapters::cli) fn parse(args: &[String]) -> Result<Self, String> {
        let mut language = None;
        let mut output = MetadataOutputOptions::block();
        let mut index = 0;
        while index < args.len() {
            if let Some(step) = output.consume(args, index)? {
                index += step;
                continue;
            }
            let value = &args[index];
            if value.starts_with('-') {
                return Err(format!(
                    "unknown syntax option: {value}\n\n{}",
                    graph_syntax_help()
                ));
            }
            if language.replace(value.clone()).is_some() {
                return Err("syntax accepts exactly one language".to_string());
            }
            index += 1;
        }
        Self::finish(output, language)
    }
    fn finish(output: MetadataOutputOptions, language: Option<String>) -> Result<Self, String> {
        if !output.help && language.is_none() {
            return Err(format!(
                "syntax requires a language\n\n{}",
                graph_syntax_help()
            ));
        }
        Ok(Self {
            language: language.unwrap_or_default(),
            output,
        })
    }
}
use crate::adapters::cli::format::graph::graph_syntax_help;

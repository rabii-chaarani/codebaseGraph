use super::Diagnostic;

impl Diagnostic {
    pub(crate) fn source_order(&self, other: &Self) -> std::cmp::Ordering {
        self.source_path
            .cmp(&other.source_path)
            .then_with(|| self.line.cmp(&other.line))
            .then_with(|| self.code.cmp(&other.code))
            .then_with(|| self.message.cmp(&other.message))
            .then_with(|| self.severity.cmp(&other.severity))
    }
}

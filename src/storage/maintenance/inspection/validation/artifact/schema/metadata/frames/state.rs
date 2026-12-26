use super::{Nesting, Span, ValidationIssue};

impl<'a> Nesting<'a> {
    pub(in super::super) fn new(
        objects: &'a mut [Option<u64>; 127],
        previous: &'a mut [Option<Span>; 127],
    ) -> Self {
        Self {
            objects,
            previous,
            depth: 0,
        }
    }
    pub(in super::super) fn finished(&self) -> bool {
        self.depth == 0
    }
    pub(in super::super) fn exit(&mut self) {
        self.depth -= 1;
    }
    pub(in super::super) fn key(
        &mut self,
        span: Span,
    ) -> Result<(u64, Option<Span>), ValidationIssue> {
        let index = self.depth - 1;
        let domain = self.objects[index].ok_or(ValidationIssue::Schema)?;
        Ok((domain, self.previous[index].replace(span)))
    }
}

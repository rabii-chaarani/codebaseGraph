use super::{scope, ByteSource, CleanupMemory, NativeUnknown, Span};
use {
    crate::storage::maintenance::collection::json::JsonToken,
    crate::storage::maintenance::collection::json::TokenKind,
};

mod value;

#[derive(Default)]
pub(super) struct KeyScan {
    depth: u64,
    awaiting_value: bool,
    span: Option<Span>,
}

impl KeyScan {
    pub(super) fn observe(
        &mut self,
        token: JsonToken,
        source: &impl ByteSource,
        memory: &CleanupMemory,
    ) -> Result<(), NativeUnknown> {
        let span = Span {
            start: token.start,
            end: token.end,
        };
        // The token immediately following the root key must be its string
        // value. A later key with the same decoded name is ambiguous.
        if self.awaiting_value {
            self.span = Some(value::capture(token.kind, span, self.span)?);
            self.awaiting_value = false;
        }
        self.depth = scope::depth_after(self.depth, token)?;
        // Nested metadata can have its own keys. Only the root key selects
        // the span used by the row projection.
        if self.depth == 1 && matches!(token.kind, TokenKind::String { key: true, .. }) {
            self.awaiting_value = value::is_key(source, span, memory)?;
        }
        Ok(())
    }

    pub(super) fn finish(self) -> Result<Option<Span>, NativeUnknown> {
        // A captured span is usable only after the root object has closed.
        if self.depth != 0 || self.awaiting_value {
            return Err(NativeUnknown::UnsupportedLayout);
        }
        Ok(self.span)
    }
}

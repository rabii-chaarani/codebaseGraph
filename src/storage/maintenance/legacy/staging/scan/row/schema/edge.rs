use super::{
    Field::*,
    NumberKind::{F64, I64},
    Property, Schema,
};

pub(super) const SCHEMA: Schema = Schema {
    required: ((1 << 12) - 1) & !(1 << 5) & !(1 << 6),
    fields: &[
        Property(b"id", Text(Some(0))),
        Property(b"kind", Text(Some(2))),
        Property(b"source_id", Text(Some(5))),
        Property(b"target_id", Text(Some(6))),
        Property(b"confidence", Number(F64, false)),
        Property(b"field_name", Text(None)),
        Property(b"child_index", Number(I64, true)),
        Property(b"line_start", Number(I64, true)),
        Property(b"line_end", Number(I64, true)),
        Property(b"byte_start", Number(I64, true)),
        Property(b"byte_end", Number(I64, true)),
        Property(b"metadata", Metadata),
    ],
};

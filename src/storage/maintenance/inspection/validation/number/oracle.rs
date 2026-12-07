use super::NumberKind;
use serde::{de::DeserializeOwned, Serialize};
use std::io::Write;

pub(super) fn write(input: &[u8], kind: NumberKind, output: &mut impl Write) -> Option<()> {
    match kind {
        NumberKind::F64 => serde_json::from_slice::<f64>(input)
            .ok()
            .filter(|value| value.is_finite())
            .and_then(|value| serde_json::to_writer(output, &value).ok()),
        NumberKind::Value => scalar::<serde_json::Number>(input, output),
        NumberKind::I64 => scalar::<i64>(input, output),
        NumberKind::U64 => scalar::<u64>(input, output),
    }
}

fn scalar<T: DeserializeOwned + Serialize>(input: &[u8], output: &mut impl Write) -> Option<()> {
    let value = serde_json::from_slice::<T>(input).ok()?;
    serde_json::to_writer(output, &value).ok()
}

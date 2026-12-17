use super::*;
pub(super) fn value_to_u64(value: &Value) -> Option<u64> {
    match value {
        Value::Int64(value) => u64::try_from(*value).ok(),
        Value::Int32(value) => u64::try_from(*value).ok(),
        Value::Int16(value) => u64::try_from(*value).ok(),
        Value::Int8(value) => u64::try_from(*value).ok(),
        Value::UInt64(value) => Some(*value),
        Value::UInt32(value) => Some(u64::from(*value)),
        Value::UInt16(value) => Some(u64::from(*value)),
        Value::UInt8(value) => Some(u64::from(*value)),
        _ => None,
    }
}

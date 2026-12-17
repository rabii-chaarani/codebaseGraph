use super::*;
use serde::de::{DeserializeSeed, Error as DeError, SeqAccess, Visitor};
use serde::Deserializer;
use std::fmt;
pub(super) fn stream_staged_nodes(
    path: &Path,
    mut callback: impl FnMut(StagedNode) -> Result<(), NativeError>,
) -> Result<(), NativeError> {
    let file = File::open(path)?;
    let mut deserializer = serde_json::Deserializer::from_reader(BufReader::new(file));
    let mut callback_error = None;
    let seed = NodeArraySeed {
        callback: &mut callback,
        callback_error: &mut callback_error,
    };
    let decode_result = seed.deserialize(&mut deserializer);
    if let Some(error) = callback_error {
        return Err(error);
    }
    decode_result.map_err(NativeError::Json)
}
impl<'de, F> DeserializeSeed<'de> for NodeArraySeed<'_, F>
where
    F: FnMut(StagedNode) -> Result<(), NativeError>,
{
    type Value = ();

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_seq(NodeArrayVisitor {
            callback: self.callback,
            callback_error: self.callback_error,
        })
    }
}
impl<'de, F> Visitor<'de> for NodeArrayVisitor<'_, F>
where
    F: FnMut(StagedNode) -> Result<(), NativeError>,
{
    type Value = ();

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON array of staged graph nodes")
    }

    fn visit_seq<A>(self, mut sequence: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        while let Some(node) = sequence.next_element::<StagedNode>()? {
            if let Err(error) = (self.callback)(node) {
                *self.callback_error = Some(error);
                return Err(A::Error::custom("staged node callback failed"));
            }
        }
        Ok(())
    }
}

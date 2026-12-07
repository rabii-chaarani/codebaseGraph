use super::Text;

pub(super) fn bounded<E: serde::de::Error>(mut text: Text, v: &str) -> Result<Text, E> {
    if v.len() > 128 {
        return Err(E::custom("generation control string too long"));
    }
    text.bytes[..v.len()].copy_from_slice(v.as_bytes());
    text.len = v.len() as u8;
    Ok(text)
}

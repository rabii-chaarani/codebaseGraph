use serde::Deserialize;

mod visit_string;
mod visitor;

pub(super) struct Text {
    pub(super) bytes: [u8; 128],
    pub(super) len: u8,
}
impl<'de> Deserialize<'de> for Text {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        de.deserialize_str(Self {
            bytes: [0; 128],
            len: 0,
        })
    }
}

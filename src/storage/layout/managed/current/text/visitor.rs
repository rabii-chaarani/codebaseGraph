use std::fmt::{Formatter, Result as FormatResult};

use serde::de::{Error, Visitor};

use super::{visit_string::bounded, Text};

impl Visitor<'_> for Text {
    type Value = Text;

    fn expecting(&self, f: &mut Formatter<'_>) -> FormatResult {
        f.write_str("bounded generation control string")
    }

    fn visit_str<E: Error>(self, v: &str) -> Result<Text, E> {
        bounded(self, v)
    }
}

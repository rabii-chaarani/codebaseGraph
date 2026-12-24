use super::*;
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Writer<'a> {
    bytes: Vec<u8>,
    ids: HashMap<&'a str, usize>,
}

impl<'a> Writer<'a> {
    pub(super) fn number(&mut self, n: usize) -> Result<()> {
        let mut value = u32::try_from(n).map_err(|_| invalid())?;
        require(self.bytes.len() < frame::RAW)?;
        while value >= 128 {
            self.bytes.push(value as u8 | 128);
            value >>= 7;
        }
        self.bytes.push(value as u8);
        Ok(())
    }

    // Zero is absent. New entries use the next consecutive ID and carry
    // their spelling inline. Hash table iteration never determines order.
    pub(super) fn text(&mut self, text: Option<&'a str>) -> Result<()> {
        let Some(text) = text else {
            return self.number(0);
        };
        if let Some(&id) = self.ids.get(text) {
            return self.number(id);
        }
        let id = self.ids.len() + 1;
        self.ids.insert(text, id);
        self.number(id)?;
        self.number(text.len())?;
        require(text.len() <= frame::RAW.saturating_sub(self.bytes.len()))?;
        self.bytes.extend_from_slice(text.as_bytes());
        Ok(())
    }

    pub(super) fn finish(self, key: [u8; 32], mut budget: budget::Budget) -> Result<Vec<u8>> {
        budget.charge::<&str>(self.ids.len())?;
        let mut prefix = Self::default();
        prefix.bytes.extend_from_slice(FORMAT);
        prefix.bytes.extend_from_slice(&key);
        prefix.number(self.ids.len())?;
        require(self.bytes.len() <= frame::RAW - prefix.bytes.len())?;
        prefix
            .bytes
            .try_reserve_exact(self.bytes.len())
            .map_err(|_| invalid())?;
        prefix.bytes.extend_from_slice(&self.bytes);
        Ok(prefix.bytes)
    }
}

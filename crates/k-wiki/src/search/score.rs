use super::*;
impl Score {
    pub(super) fn add(&mut self, field: &str, points: u32) {
        if points > 0 {
            self.total += points;
            self.fields.insert(field.into());
        }
    }
    pub(super) fn terms(&mut self, field: &str, weight: u32, tokens: &[String], values: &[String]) {
        for token in tokens {
            if values.iter().any(|v| v.contains(token)) {
                self.add(field, weight);
            }
        }
    }
}

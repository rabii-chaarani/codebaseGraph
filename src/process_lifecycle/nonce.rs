use super::*;
pub(super) fn random_id() -> Result<String, String> {
    let mut b = [0; 32];
    getrandom::fill(&mut b).map_err(err)?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

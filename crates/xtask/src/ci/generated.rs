pub(super) fn checked_text(bytes: &[u8]) -> Result<&str, ()> {
    let text = std::str::from_utf8(bytes).map_err(|_| ())?;
    if text
        .as_bytes()
        .windows(3)
        .any(|window| window == [39, 39, 39])
        || text.contains("\"\"\"")
        || text.contains('\r')
    {
        return Err(());
    }
    Ok(text)
}

use super::*;

pub(super) fn build(
    shard: Option<Shard>,
    unsharded: &[Vec<String>],
    executable: &Path,
    output: &Path,
) -> Result<Vec<Vec<String>>, String> {
    let Some(shard) = shard else {
        return Ok(unsharded.to_vec());
    };
    let mut planned = Vec::new();
    for (index, args) in unsharded.iter().enumerate() {
        // Keep the existing focused preflight once, and all doctests once.
        if args.iter().any(|a| ["--", "--doc"].contains(&a.as_str())) {
            if shard.part == 1 {
                planned.push(args.clone());
            }
            continue;
        }
        planned.extend(select(shard, index, args, executable, output)?);
    }
    Ok(planned)
}
fn select(
    shard: Shard,
    index: usize,
    args: &[String],
    executable: &Path,
    output: &Path,
) -> Result<Vec<Vec<String>>, String> {
    let listed = listing::record(&format!("source-{index}"), args, executable, output)?;
    let listing = std::str::from_utf8(&listed).map_err(|e| e.to_string())?;
    let (cases, chunks) = shard.commands(args, listing)?;
    fs::write(
        output.join(format!("source-{index}-selection.json")),
        serde_json::to_vec_pretty(&json!({"part":shard.part,"total":shard.total,
                    "selected_cases":cases,"commands":chunks}))
        .unwrap(),
    )
    .map_err(|e| e.to_string())?;
    Ok(chunks)
}

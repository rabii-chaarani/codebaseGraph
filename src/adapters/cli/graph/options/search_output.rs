pub(super) fn collect(
    args: &[String],
    index: usize,
    output_args: &mut Vec<String>,
) -> Option<usize> {
    match args[index].as_str() {
        "-h" | "--help" | "--json" | "--pretty" => {
            output_args.push(args[index].clone());
            Some(1)
        }
        "--format" | "--output-format" => {
            output_args.push(args[index].clone());
            if let Some(value) = args.get(index + 1) {
                output_args.push(value.clone());
            }
            Some(2)
        }
        _ => None,
    }
}

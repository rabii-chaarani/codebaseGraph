pub(super) fn inverse_document_frequency(document_count: u64, document_frequency: u32) -> f64 {
    let n = document_count as f64;
    let df = document_frequency as f64;
    (1.0 + ((n - df + 0.5) / (df + 0.5))).ln()
}

pub(super) fn bm25_term_score(
    term_frequency: u32,
    length: u32,
    average_length: f64,
    idf: f64,
) -> f64 {
    const K1: f64 = 1.2;
    const B: f64 = 0.75;
    let tf = term_frequency as f64;
    let length_ratio = if average_length > 0.0 {
        length as f64 / average_length
    } else {
        0.0
    };
    idf * ((tf * (K1 + 1.0)) / (tf + K1 * (1.0 - B + B * length_ratio)))
}

pub(super) fn round6(value: f64) -> f64 {
    (value * 1_000_000.0).round() / 1_000_000.0
}

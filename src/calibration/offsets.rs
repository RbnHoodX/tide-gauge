/// Apply a fixed offset to every value in the slice.
pub fn apply_offset(values: &[f64], offset: f64) -> Vec<f64> {
    values.iter().map(|v| v + offset).collect()
}

/// Apply datum correction to a single value.
pub fn datum_correction(value: f64, datum: f64) -> f64 {
    value - datum
}

/// Apply individual offsets to each value (element-wise).
/// If lengths differ, the shorter length is used.
pub fn batch_calibrate(values: &[f64], offsets: &[f64]) -> Vec<f64> {
    values.iter()
        .zip(offsets.iter())
        .map(|(v, o)| v + o)
        .collect()
}

/// Compute zero drift: the cumulative deviation from the first value.
pub fn zero_drift(values: &[f64]) -> Vec<f64> {
    if values.is_empty() { return Vec::new(); }
    let baseline = values[0];
    values.iter().map(|v| v - baseline).collect()
}

/// Table of standard datum offsets for common reference frames.
pub fn standard_datums() -> Vec<(&'static str, f64)> {
    vec![
        ("MLLW", 0.0),
        ("MLW", 0.12),
        ("MSL", 0.87),
        ("MHW", 1.62),
        ("MHHW", 1.78),
        ("NAVD88", 0.91),
    ]
}

/// Look up a datum offset by name.
pub fn lookup_datum(name: &str) -> Option<f64> {
    standard_datums().iter()
        .find(|(n, _)| *n == name)
        .map(|(_, v)| *v)
}

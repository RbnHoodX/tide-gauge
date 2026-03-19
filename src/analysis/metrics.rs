/// Compute the arithmetic mean of a slice of values.
pub fn mean(values: &[f64]) -> f64 {
    if values.is_empty() { return 0.0; }
    let sum: f64 = values.iter().sum();
    sum / values.len() as f64
}

/// Compute the standard deviation (population) of a slice.
pub fn std_dev(values: &[f64]) -> f64 {
    if values.is_empty() { return 0.0; }
    let avg = mean(values);
    let variance = values.iter()
        .map(|v| (v - avg).powi(2))
        .sum::<f64>() / values.len() as f64;
    variance.sqrt()
}

/// Return the (min, max) of a slice.
pub fn min_max(values: &[f64]) -> (f64, f64) {
    if values.is_empty() { return (0.0, 0.0); }
    let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    (min, max)
}

/// Compute a given percentile (0.0 to 100.0) using linear interpolation.
pub fn percentile(values: &[f64], p: f64) -> f64 {
    if values.is_empty() { return 0.0; }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let idx = (p / 100.0) * (sorted.len() - 1) as f64;
    let lower = idx.floor() as usize;
    let upper = idx.ceil() as usize;
    if lower == upper { return sorted[lower]; }
    let frac = idx - lower as f64;
    sorted[lower] * (1.0 - frac) + sorted[upper] * frac
}

/// The spread between min and max.
pub fn range_spread(values: &[f64]) -> f64 {
    let (lo, hi) = min_max(values);
    hi - lo
}

/// Count values strictly above a threshold.
pub fn count_above(values: &[f64], threshold: f64) -> usize {
    values.iter().filter(|&&v| v > threshold).count()
}

/// Count values strictly below a threshold.
pub fn count_below(values: &[f64], threshold: f64) -> usize {
    values.iter().filter(|&&v| v < threshold).count()
}

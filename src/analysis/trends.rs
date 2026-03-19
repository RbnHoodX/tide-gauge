/// Compute a simple moving average with the given window size.
pub fn moving_average(values: &[f64], window: usize) -> Vec<f64> {
    if window == 0 || values.len() < window {
        return Vec::new();
    }
    let mut result = Vec::with_capacity(values.len() - window + 1);
    let mut sum: f64 = values[..window].iter().sum();
    result.push(sum / window as f64);
    for i in window..values.len() {
        sum += values[i] - values[i - window];
        result.push(sum / window as f64);
    }
    result
}

/// Compute the rate of change between consecutive values.
pub fn rate_of_change(values: &[f64]) -> Vec<f64> {
    if values.len() < 2 { return Vec::new(); }
    values.windows(2).map(|w| w[1] - w[0]).collect()
}

/// Detect peak indices where the value exceeds the threshold
/// and is greater than both neighbors.
pub fn detect_peaks(values: &[f64], threshold: f64) -> Vec<usize> {
    if values.len() < 3 { return Vec::new(); }
    let mut peaks = Vec::new();
    for i in 1..values.len() - 1 {
        if values[i] > threshold
            && values[i] > values[i - 1]
            && values[i] > values[i + 1]
        {
            peaks.push(i);
        }
    }
    peaks
}

/// Classify the overall trend of the data.
pub fn classify_trend(values: &[f64]) -> &'static str {
    if values.len() < 2 { return "stable"; }
    let first_half = &values[..values.len() / 2];
    let second_half = &values[values.len() / 2..];
    let avg_first: f64 = first_half.iter().sum::<f64>() / first_half.len() as f64;
    let avg_second: f64 = second_half.iter().sum::<f64>() / second_half.len() as f64;
    let diff = avg_second - avg_first;
    if diff > 0.1 {
        "rising"
    } else if diff < -0.1 {
        "falling"
    } else {
        "stable"
    }
}

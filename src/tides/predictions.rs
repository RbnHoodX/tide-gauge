/// Predict the next high tide level from current level and rate of change.
pub fn predict_next_high(current: f64, rate: f64) -> f64 {
    if rate <= 0.0 { return current; }
    // Simple projection: assume parabolic approach to peak
    current + (rate * rate) / 2.0
}

/// Predict the next low tide level from current level and rate of change.
pub fn predict_next_low(current: f64, rate: f64) -> f64 {
    if rate >= 0.0 { return current; }
    current - (rate * rate) / 2.0
}

/// Compute the tidal range (difference between high and low).
pub fn tidal_range(high: f64, low: f64) -> f64 {
    (high - low).abs()
}

/// Classify a tide by its range.
pub fn classify_tide(range: f64) -> &'static str {
    if range < 0.5 {
        "micro"
    } else if range < 2.0 {
        "meso"
    } else if range < 4.0 {
        "macro"
    } else {
        "hyper"
    }
}

/// Compute spring/neap factor based on day of month.
/// Returns a multiplier near 1.0 with spring tides around days 1 and 15.
pub fn spring_neap_factor(day_of_month: u32) -> f64 {
    let phase = (day_of_month as f64) * std::f64::consts::PI / 14.5;
    1.0 + 0.15 * phase.cos()
}

/// Table of typical tidal ranges for reference stations.
pub fn reference_ranges() -> Vec<(&'static str, f64, f64)> {
    vec![
        ("Boston", -0.2, 3.1),
        ("San Francisco", 0.0, 1.8),
        ("London", -0.5, 6.5),
        ("Sydney", 0.1, 1.9),
        ("Tokyo", -0.1, 2.0),
    ]
}

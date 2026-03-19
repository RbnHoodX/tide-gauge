/// M2 (principal lunar) tidal component.
/// Period: ~12.42 hours. Returns height contribution in meters.
pub fn m2_component(time_hours: f64) -> f64 {
    let period = 12.4206;
    let omega = 2.0 * std::f64::consts::PI / period;
    0.5 * (omega * time_hours).sin()
}

/// S2 (principal solar) tidal component.
/// Period: 12.00 hours.
pub fn s2_component(time_hours: f64) -> f64 {
    let period = 12.0;
    let omega = 2.0 * std::f64::consts::PI / period;
    0.22 * (omega * time_hours).sin()
}

/// Combined M2 + S2 harmonic prediction.
pub fn combined_harmonic(time_hours: f64) -> f64 {
    m2_component(time_hours) + s2_component(time_hours)
}

/// Estimate the dominant harmonic amplitude from a series of values.
pub fn harmonic_amplitude(values: &[f64]) -> f64 {
    if values.is_empty() { return 0.0; }
    let mean: f64 = values.iter().sum::<f64>() / values.len() as f64;
    let max_dev = values.iter()
        .map(|v| (v - mean).abs())
        .fold(0.0f64, f64::max);
    max_dev
}

/// Estimate phase angle in degrees from a series of values.
/// Uses zero-crossing detection on the first rising edge.
pub fn phase_angle(values: &[f64]) -> f64 {
    if values.len() < 2 { return 0.0; }
    let mean: f64 = values.iter().sum::<f64>() / values.len() as f64;
    for i in 1..values.len() {
        let prev = values[i - 1] - mean;
        let curr = values[i] - mean;
        if prev <= 0.0 && curr > 0.0 {
            let frac = prev.abs() / (curr - prev).abs();
            let position = (i as f64 - 1.0 + frac) / values.len() as f64;
            return position * 360.0;
        }
    }
    0.0
}

/// Standard harmonic constituent names and periods (hours).
pub fn constituent_table() -> Vec<(&'static str, f64)> {
    vec![
        ("M2", 12.4206),
        ("S2", 12.0000),
        ("N2", 12.6584),
        ("K1", 23.9345),
        ("O1", 25.8193),
        ("M4", 6.2103),
    ]
}

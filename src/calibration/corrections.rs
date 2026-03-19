/// Apply a temperature-based correction factor.
/// Correction coefficient: 0.0002 per degree C deviation from 15C.
pub fn temperature_correction(value: f64, temp: f64) -> f64 {
    let coeff = 0.0002;
    let deviation = temp - 15.0;
    value * (1.0 + coeff * deviation)
}

/// Apply a pressure-based correction factor.
/// Standard pressure is 1013.25 hPa.
pub fn pressure_correction(value: f64, pressure: f64) -> f64 {
    let standard = 1013.25;
    let factor = (standard - pressure) * 0.01;
    value + factor
}

/// Apply a seasonal adjustment based on month (1-12).
/// Returns the adjusted value with a sinusoidal seasonal component.
pub fn seasonal_adjustment(value: f64, month: u32) -> f64 {
    let phase = (month as f64 - 1.0) * std::f64::consts::PI / 6.0;
    let adjustment = 0.05 * phase.sin();
    value + adjustment
}

/// Assign a quality flag based on value bounds.
/// Returns "good" if within range, "suspect" if within 10% of bounds,
/// or "bad" if outside bounds.
pub fn quality_flag(value: f64, min: f64, max: f64) -> &'static str {
    if value < min || value > max {
        return "bad";
    }
    let range = max - min;
    let margin = range * 0.1;
    if value < min + margin || value > max - margin {
        "suspect"
    } else {
        "good"
    }
}

/// Table of typical correction factors by sensor type.
pub fn correction_table() -> Vec<(&'static str, f64)> {
    vec![
        ("tide", 1.000),
        ("wave", 0.998),
        ("current", 1.002),
        ("pressure", 0.995),
        ("temperature", 1.001),
    ]
}

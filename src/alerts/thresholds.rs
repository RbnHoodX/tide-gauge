/// Check if a water level exceeds high or low thresholds.
/// Returns "high", "low", or "normal".
pub fn check_level(value: f64, high: f64, low: f64) -> &'static str {
    if value >= high {
        "high"
    } else if value <= low {
        "low"
    } else {
        "normal"
    }
}

/// Determine alert severity on a 0-3 scale.
/// thresholds is a sorted slice of [warn, alert, critical] levels.
pub fn alert_severity(value: f64, thresholds: &[f64]) -> u32 {
    let abs_val = value.abs();
    let mut severity = 0u32;
    for t in thresholds {
        if abs_val >= *t {
            severity += 1;
        }
    }
    severity
}

/// Count consecutive values that exceed a threshold.
pub fn consecutive_exceedances(values: &[f64], threshold: f64) -> usize {
    let mut max_run = 0usize;
    let mut current_run = 0usize;
    for v in values {
        if v.abs() > threshold {
            current_run += 1;
            if current_run > max_run { max_run = current_run; }
        } else {
            current_run = 0;
        }
    }
    max_run
}

/// Build an alert message string.
pub fn alert_message(sensor_name: &str, value: f64, severity: u32) -> String {
    let level = match severity {
        0 => "INFO",
        1 => "WARNING",
        2 => "ALERT",
        _ => "CRITICAL",
    };
    format!("[{}] Sensor '{}': value {:.3} exceeded threshold", level, sensor_name, value)
}

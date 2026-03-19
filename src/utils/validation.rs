use crate::config;

/// Check if a sensor name is valid (non-empty, <= 100 chars, alphanumeric/space/dash/underscore).
pub fn is_valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 100
        && name.chars().all(|c| c.is_alphanumeric() || c == ' ' || c == '-' || c == '_')
}

/// Check if a sensor kind is one of the supported kinds.
pub fn is_valid_kind(kind: &str) -> bool {
    config::supported_kinds().contains(&kind)
}

/// Check if a reading value is finite and within reasonable bounds.
pub fn is_valid_value(v: f64) -> bool {
    v.is_finite() && v >= -100.0 && v <= 100.0
}

/// Validate sensor data, returning Ok or an error message.
pub fn validate_sensor_data(name: &str, kind: &str) -> Result<(), String> {
    if !is_valid_name(name) {
        return Err(format!("invalid sensor name: '{}'", name));
    }
    if !is_valid_kind(kind) {
        return Err(format!("unsupported kind: '{}'. supported: {:?}", kind, config::supported_kinds()));
    }
    Ok(())
}

/// Validate reading data, returning Ok or an error message.
pub fn validate_reading_data(sensor_id: u32, value: f64) -> Result<(), String> {
    if sensor_id == 0 {
        return Err("sensor_id must be > 0".to_string());
    }
    if !is_valid_value(value) {
        return Err(format!("invalid value: {}", value));
    }
    Ok(())
}

/// Batch-validate a list of values, returning indices of invalid ones.
pub fn find_invalid_values(values: &[f64]) -> Vec<usize> {
    values.iter()
        .enumerate()
        .filter(|(_, v)| !is_valid_value(**v))
        .map(|(i, _)| i)
        .collect()
}

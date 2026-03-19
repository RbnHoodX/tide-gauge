use crate::reading::Reading;
use crate::sensor::Sensor;

/// Find sensors whose name contains the given pattern (case-insensitive).
pub fn find_by_name<'a>(sensors: &'a [&Sensor], pattern: &str) -> Vec<&'a &'a Sensor> {
    let lower = pattern.to_lowercase();
    sensors.iter()
        .filter(|s| s.name().to_lowercase().contains(&lower))
        .collect()
}

/// Find readings with values in the [min, max] range (inclusive).
pub fn find_readings_in_range<'a>(readings: &'a [Reading], min: f64, max: f64) -> Vec<&'a Reading> {
    readings.iter()
        .filter(|r| r.value() >= min && r.value() <= max)
        .collect()
}

/// Find the reading with the highest value.
pub fn find_peak_reading(readings: &[Reading]) -> Option<&Reading> {
    readings.iter()
        .max_by(|a, b| a.value().partial_cmp(&b.value()).unwrap())
}

/// Find the last reading in the slice (most recently added).
pub fn find_latest(readings: &[Reading]) -> Option<&Reading> {
    readings.last()
}

/// Find all readings for a given sensor id.
pub fn find_by_sensor(readings: &[Reading], sensor_id: u32) -> Vec<&Reading> {
    readings.iter()
        .filter(|r| r.sensor_id() == sensor_id)
        .collect()
}

/// Count unique sensor ids present in readings.
pub fn count_unique_sensors(readings: &[Reading]) -> usize {
    let mut ids: Vec<u32> = readings.iter().map(|r| r.sensor_id()).collect();
    ids.sort();
    ids.dedup();
    ids.len()
}

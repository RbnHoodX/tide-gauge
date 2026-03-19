use tide_gauge::utils::formatting;
use tide_gauge::utils::validation;
use tide_gauge::utils::search;
use tide_gauge::reading::Reading;
use tide_gauge::sensor::Sensor;

#[test]
fn test_format_value_two_decimals() {
    assert_eq!(formatting::format_value(3.14159, 2), "3.14");
}

#[test]
fn test_format_value_zero_decimals() {
    assert_eq!(formatting::format_value(3.7, 0), "4");
}

#[test]
fn test_format_value_many_decimals() {
    let s = formatting::format_value(1.0, 6);
    assert_eq!(s, "1.000000");
}

#[test]
fn test_format_sensor_line() {
    let s = formatting::format_sensor_line(1, "Gauge A", "tide");
    assert_eq!(s, "[1] Gauge A (tide)");
}

#[test]
fn test_format_reading_line() {
    let mut r = Reading::new(1, 2.5, "note");
    r.set_id(10);
    let s = formatting::format_reading_line(&r);
    assert!(s.contains("R10"));
    assert!(s.contains("sensor=1"));
}

#[test]
fn test_truncate_short() {
    assert_eq!(formatting::truncate("hi", 10), "hi");
}

#[test]
fn test_truncate_exact() {
    assert_eq!(formatting::truncate("hello", 5), "hello");
}

#[test]
fn test_truncate_long() {
    assert_eq!(formatting::truncate("hello world", 8), "hello...");
}

#[test]
fn test_pad_right() {
    assert_eq!(formatting::pad_right("hi", 5), "hi   ");
}

#[test]
fn test_pad_right_exact() {
    assert_eq!(formatting::pad_right("abc", 3), "abc");
}

#[test]
fn test_format_table_row() {
    let row = formatting::format_table_row(&["a", "b"], &[5, 5]);
    assert!(row.contains("a"));
    assert!(row.contains("|"));
}

#[test]
fn test_table_separator() {
    let sep = formatting::table_separator(&[5, 5]);
    assert!(sep.contains("-----"));
    assert!(sep.contains("-+-"));
}

#[test]
fn test_is_valid_name() {
    assert!(validation::is_valid_name("Harbor Gauge"));
    assert!(validation::is_valid_name("Gauge-01_v2"));
    assert!(!validation::is_valid_name(""));
}

#[test]
fn test_is_valid_name_special() {
    assert!(!validation::is_valid_name("bad@name"));
}

#[test]
fn test_is_valid_kind() {
    assert!(validation::is_valid_kind("tide"));
    assert!(validation::is_valid_kind("wave"));
    assert!(!validation::is_valid_kind("unknown"));
}

#[test]
fn test_is_valid_value() {
    assert!(validation::is_valid_value(1.5));
    assert!(validation::is_valid_value(-50.0));
    assert!(!validation::is_valid_value(f64::NAN));
    assert!(!validation::is_valid_value(200.0));
}

#[test]
fn test_validate_sensor_data_ok() {
    assert!(validation::validate_sensor_data("Gauge", "tide").is_ok());
}

#[test]
fn test_validate_sensor_data_bad_name() {
    assert!(validation::validate_sensor_data("", "tide").is_err());
}

#[test]
fn test_validate_sensor_data_bad_kind() {
    assert!(validation::validate_sensor_data("X", "fake").is_err());
}

#[test]
fn test_validate_reading_data_ok() {
    assert!(validation::validate_reading_data(1, 1.5).is_ok());
}

#[test]
fn test_validate_reading_data_zero_id() {
    assert!(validation::validate_reading_data(0, 1.0).is_err());
}

#[test]
fn test_validate_reading_data_bad_value() {
    assert!(validation::validate_reading_data(1, f64::INFINITY).is_err());
}

#[test]
fn test_find_invalid_values() {
    let invalids = validation::find_invalid_values(&[1.0, f64::NAN, 2.0, 999.0]);
    assert_eq!(invalids, vec![1, 3]);
}

#[test]
fn test_find_by_name() {
    let s1 = Sensor::new("Harbor Gauge", "tide");
    let s2 = Sensor::new("Offshore Buoy", "wave");
    let sensors: Vec<&Sensor> = vec![&s1, &s2];
    let found = search::find_by_name(&sensors, "harbor");
    assert_eq!(found.len(), 1);
}

#[test]
fn test_find_by_name_no_match() {
    let s1 = Sensor::new("Gauge", "tide");
    let sensors: Vec<&Sensor> = vec![&s1];
    assert!(search::find_by_name(&sensors, "xyz").is_empty());
}

#[test]
fn test_find_readings_in_range() {
    let r1 = Reading::new(1, 1.0, "");
    let r2 = Reading::new(1, 5.0, "");
    let r3 = Reading::new(1, 3.0, "");
    let readings = [r1, r2, r3];
    let found = search::find_readings_in_range(&readings, 2.0, 4.0);
    assert_eq!(found.len(), 1);
}

#[test]
fn test_find_peak_reading() {
    let r1 = Reading::new(1, 1.0, "");
    let r2 = Reading::new(1, 5.0, "");
    let r3 = Reading::new(1, 3.0, "");
    let readings = [r1, r2, r3];
    let peak = search::find_peak_reading(&readings).unwrap();
    assert!((peak.value() - 5.0).abs() < 1e-9);
}

#[test]
fn test_find_peak_reading_empty() {
    let readings: Vec<Reading> = vec![];
    assert!(search::find_peak_reading(&readings).is_none());
}

#[test]
fn test_find_latest() {
    let r1 = Reading::new(1, 1.0, "first");
    let r2 = Reading::new(1, 2.0, "second");
    let readings = [r1, r2];
    let latest = search::find_latest(&readings).unwrap();
    assert_eq!(latest.note(), "second");
}

#[test]
fn test_find_latest_empty() {
    let readings: Vec<Reading> = vec![];
    assert!(search::find_latest(&readings).is_none());
}

#[test]
fn test_find_by_sensor() {
    let r1 = Reading::new(1, 1.0, "");
    let r2 = Reading::new(2, 2.0, "");
    let r3 = Reading::new(1, 3.0, "");
    let readings = [r1, r2, r3];
    let found = search::find_by_sensor(&readings, 1);
    assert_eq!(found.len(), 2);
}

#[test]
fn test_count_unique_sensors() {
    let r1 = Reading::new(1, 1.0, "");
    let r2 = Reading::new(2, 2.0, "");
    let r3 = Reading::new(1, 3.0, "");
    assert_eq!(search::count_unique_sensors(&[r1, r2, r3]), 2);
}

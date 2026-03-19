use tide_gauge::reading::{Reading, ReadingLog};

#[test]
fn test_reading_new() {
    let r = Reading::new(1, 2.5, "test note");
    assert_eq!(r.sensor_id(), 1);
    assert!((r.value() - 2.5).abs() < 1e-9);
    assert_eq!(r.note(), "test note");
}

#[test]
fn test_reading_default_id() {
    let r = Reading::new(5, 1.0, "x");
    assert_eq!(r.id(), 0);
}

#[test]
fn test_reading_set_id() {
    let mut r = Reading::new(1, 0.0, "");
    r.set_id(42);
    assert_eq!(r.id(), 42);
}

#[test]
fn test_reading_clone() {
    let r = Reading::new(1, 3.14, "pi");
    let r2 = r.clone();
    assert_eq!(r2.sensor_id(), 1);
    assert!((r2.value() - 3.14).abs() < 1e-9);
}

#[test]
fn test_reading_negative_value() {
    let r = Reading::new(2, -1.5, "low tide");
    assert!((r.value() - (-1.5)).abs() < 1e-9);
}

#[test]
fn test_reading_empty_note() {
    let r = Reading::new(1, 0.0, "");
    assert_eq!(r.note(), "");
}

#[test]
fn test_log_new() {
    let log = ReadingLog::new();
    assert!(log.is_empty());
    assert_eq!(log.len(), 0);
}

#[test]
fn test_log_record_one() {
    let mut log = ReadingLog::new();
    let r = Reading::new(1, 1.0, "first");
    let recorded = log.record(r);
    assert_eq!(recorded.id(), 1);
    assert_eq!(log.len(), 1);
}

#[test]
fn test_log_record_multiple() {
    let mut log = ReadingLog::new();
    log.record(Reading::new(1, 1.0, "a"));
    log.record(Reading::new(1, 2.0, "b"));
    log.record(Reading::new(2, 3.0, "c"));
    assert_eq!(log.len(), 3);
}

#[test]
fn test_log_auto_increment_id() {
    let mut log = ReadingLog::new();
    let r1 = log.record(Reading::new(1, 0.0, "")).id();
    let r2 = log.record(Reading::new(1, 0.0, "")).id();
    assert_eq!(r1, 1);
    assert_eq!(r2, 2);
}

#[test]
fn test_log_entries() {
    let mut log = ReadingLog::new();
    log.record(Reading::new(1, 5.0, "x"));
    let entries = log.entries();
    assert_eq!(entries.len(), 1);
    assert!((entries[0].value() - 5.0).abs() < 1e-9);
}

#[test]
fn test_log_entries_for() {
    let mut log = ReadingLog::new();
    log.record(Reading::new(1, 1.0, ""));
    log.record(Reading::new(2, 2.0, ""));
    log.record(Reading::new(1, 3.0, ""));
    let sensor1 = log.entries_for(1);
    assert_eq!(sensor1.len(), 2);
}

#[test]
fn test_log_total_for() {
    let mut log = ReadingLog::new();
    log.record(Reading::new(1, 1.5, ""));
    log.record(Reading::new(1, 2.5, ""));
    log.record(Reading::new(2, 10.0, ""));
    assert!((log.total_for(1) - 4.0).abs() < 1e-9);
}

#[test]
fn test_log_peak_for() {
    let mut log = ReadingLog::new();
    log.record(Reading::new(1, 1.0, ""));
    log.record(Reading::new(1, 5.0, ""));
    log.record(Reading::new(1, 3.0, ""));
    assert!((log.peak_for(1) - 5.0).abs() < 1e-9);
}

#[test]
fn test_log_total_for_missing_sensor() {
    let log = ReadingLog::new();
    assert!((log.total_for(99) - 0.0).abs() < 1e-9);
}

#[test]
fn test_log_is_empty() {
    let mut log = ReadingLog::new();
    assert!(log.is_empty());
    log.record(Reading::new(1, 0.0, ""));
    assert!(!log.is_empty());
}

#[test]
fn test_log_entries_for_empty() {
    let log = ReadingLog::new();
    assert!(log.entries_for(1).is_empty());
}

#[test]
fn test_reading_large_value() {
    let r = Reading::new(1, 99999.99, "extreme");
    assert!((r.value() - 99999.99).abs() < 1e-6);
}

#[test]
fn test_reading_zero_value() {
    let r = Reading::new(1, 0.0, "zero");
    assert!((r.value() - 0.0).abs() < 1e-9);
}

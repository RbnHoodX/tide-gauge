use tide_gauge::sensor::Sensor;

#[test]
fn test_sensor_new() {
    let s = Sensor::new("Harbor Gauge", "tide");
    assert_eq!(s.name(), "Harbor Gauge");
    assert_eq!(s.kind(), "tide");
}

#[test]
fn test_sensor_default_id() {
    let s = Sensor::new("Test", "wave");
    assert_eq!(s.id(), 0);
}

#[test]
fn test_sensor_set_id() {
    let mut s = Sensor::new("Probe", "current");
    s.set_id(7);
    assert_eq!(s.id(), 7);
}

#[test]
fn test_sensor_set_id_overwrite() {
    let mut s = Sensor::new("A", "tide");
    s.set_id(1);
    s.set_id(2);
    assert_eq!(s.id(), 2);
}

#[test]
fn test_sensor_name_with_spaces() {
    let s = Sensor::new("North Channel Buoy", "wave");
    assert_eq!(s.name(), "North Channel Buoy");
}

#[test]
fn test_sensor_kind_pressure() {
    let s = Sensor::new("Barometer", "pressure");
    assert_eq!(s.kind(), "pressure");
}

#[test]
fn test_sensor_kind_temperature() {
    let s = Sensor::new("Thermometer", "temperature");
    assert_eq!(s.kind(), "temperature");
}

#[test]
fn test_sensor_debug_format() {
    let s = Sensor::new("Test", "tide");
    let debug = format!("{:?}", s);
    assert!(debug.contains("Test"));
    assert!(debug.contains("tide"));
}

#[test]
fn test_sensor_empty_name() {
    let s = Sensor::new("", "tide");
    assert_eq!(s.name(), "");
}

#[test]
fn test_sensor_empty_kind() {
    let s = Sensor::new("X", "");
    assert_eq!(s.kind(), "");
}

#[test]
fn test_sensor_long_name() {
    let name = "A".repeat(200);
    let s = Sensor::new(&name, "tide");
    assert_eq!(s.name().len(), 200);
}

#[test]
fn test_sensor_special_chars() {
    let s = Sensor::new("Gauge-01_v2", "tide");
    assert_eq!(s.name(), "Gauge-01_v2");
}

#[test]
fn test_sensor_id_zero() {
    let mut s = Sensor::new("Z", "wave");
    s.set_id(0);
    assert_eq!(s.id(), 0);
}

#[test]
fn test_sensor_id_max() {
    let mut s = Sensor::new("Max", "tide");
    s.set_id(u32::MAX);
    assert_eq!(s.id(), u32::MAX);
}

#[test]
fn test_sensor_multiple_instances() {
    let s1 = Sensor::new("A", "tide");
    let s2 = Sensor::new("B", "wave");
    assert_ne!(s1.name(), s2.name());
    assert_ne!(s1.kind(), s2.kind());
}

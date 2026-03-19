mod common;
use tide_gauge::station::Station;

#[test]
fn test_station_new() {
    let st = Station::new();
    assert!(st.sensors().is_empty());
    assert!(st.entries().is_empty());
}

#[test]
fn test_create_sensor() {
    let mut st = Station::new();
    let id = st.create_sensor("Gauge A", "tide");
    assert_eq!(id, 1);
}

#[test]
fn test_create_multiple_sensors() {
    let mut st = Station::new();
    let id1 = st.create_sensor("A", "tide");
    let id2 = st.create_sensor("B", "wave");
    let id3 = st.create_sensor("C", "current");
    assert_eq!(id1, 1);
    assert_eq!(id2, 2);
    assert_eq!(id3, 3);
}

#[test]
fn test_get_sensor() {
    let mut st = Station::new();
    let id = st.create_sensor("Test", "tide");
    let sensor = st.get_sensor(id).unwrap();
    assert_eq!(sensor.name(), "Test");
    assert_eq!(sensor.kind(), "tide");
}

#[test]
fn test_get_sensor_missing() {
    let st = Station::new();
    assert!(st.get_sensor(99).is_none());
}

#[test]
fn test_sensors_list() {
    let mut st = Station::new();
    st.create_sensor("A", "tide");
    st.create_sensor("B", "wave");
    assert_eq!(st.sensors().len(), 2);
}

#[test]
fn test_record_reading() {
    let mut st = Station::new();
    let sid = st.create_sensor("G", "tide");
    let rid = st.record(sid, 1.5, "test").unwrap();
    assert_eq!(rid, 1);
}

#[test]
fn test_record_invalid_sensor() {
    let mut st = Station::new();
    let result = st.record(99, 1.0, "bad");
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("not found"));
}

#[test]
fn test_record_nan_value() {
    let mut st = Station::new();
    let sid = st.create_sensor("G", "tide");
    let result = st.record(sid, f64::NAN, "nan");
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("NaN"));
}

#[test]
fn test_entries() {
    let mut st = Station::new();
    let sid = st.create_sensor("G", "tide");
    st.record(sid, 1.0, "a").unwrap();
    st.record(sid, 2.0, "b").unwrap();
    assert_eq!(st.entries().len(), 2);
}

#[test]
fn test_water_level() {
    let mut st = Station::new();
    let sid = st.create_sensor("G", "tide");
    st.record(sid, 1.0, "").unwrap();
    st.record(sid, 2.5, "").unwrap();
    assert!((st.water_level(sid) - 3.5).abs() < 1e-9);
}

#[test]
fn test_water_level_no_readings() {
    let mut st = Station::new();
    let sid = st.create_sensor("G", "tide");
    assert!((st.water_level(sid) - 0.0).abs() < 1e-9);
}

#[test]
fn test_log_accessor() {
    let mut st = Station::new();
    let sid = st.create_sensor("G", "tide");
    st.record(sid, 1.0, "").unwrap();
    assert_eq!(st.log().len(), 1);
}

#[test]
fn test_sample_station() {
    let st = common::create_sample_station();
    assert_eq!(st.sensors().len(), 3);
    assert_eq!(st.entries().len(), 7);
}

#[test]
fn test_empty_station() {
    let st = common::create_empty_station();
    assert!(st.sensors().is_empty());
    assert!(st.entries().is_empty());
}

#[test]
fn test_record_multiple_sensors() {
    let mut st = Station::new();
    let s1 = st.create_sensor("A", "tide");
    let s2 = st.create_sensor("B", "wave");
    st.record(s1, 1.0, "").unwrap();
    st.record(s2, 2.0, "").unwrap();
    assert_eq!(st.entries().len(), 2);
    assert!((st.water_level(s1) - 1.0).abs() < 1e-9);
    assert!((st.water_level(s2) - 2.0).abs() < 1e-9);
}

#[test]
fn test_record_negative_value() {
    let mut st = Station::new();
    let sid = st.create_sensor("G", "tide");
    let rid = st.record(sid, -0.5, "low").unwrap();
    assert_eq!(rid, 1);
}

#[test]
fn test_record_zero_value() {
    let mut st = Station::new();
    let sid = st.create_sensor("G", "tide");
    st.record(sid, 0.0, "zero").unwrap();
    assert!((st.water_level(sid) - 0.0).abs() < 1e-9);
}

#[test]
fn test_sensor_id_matches() {
    let mut st = Station::new();
    let sid = st.create_sensor("G", "tide");
    let sensor = st.get_sensor(sid).unwrap();
    assert_eq!(sensor.id(), sid);
}

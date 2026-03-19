use tide_gauge::export::formats;
use tide_gauge::export::serializer;
use tide_gauge::reading::Reading;

#[test]
fn test_to_csv_line() {
    let mut r = Reading::new(1, 2.5, "test");
    r.set_id(10);
    let csv = formats::to_csv_line(&r);
    assert!(csv.contains("10"));
    assert!(csv.contains("2.5"));
    assert!(csv.contains("test"));
}

#[test]
fn test_to_json_value() {
    let mut r = Reading::new(2, 3.14, "pi");
    r.set_id(5);
    let json = formats::to_json_value(&r);
    assert!(json.contains("\"id\":5"));
    assert!(json.contains("\"sensor_id\":2"));
    assert!(json.contains("pi"));
}

#[test]
fn test_format_header() {
    let h = formats::format_header(&["id", "value", "note"]);
    assert_eq!(h, "id,value,note");
}

#[test]
fn test_format_header_single() {
    assert_eq!(formats::format_header(&["x"]), "x");
}

#[test]
fn test_format_timestamp_midnight() {
    assert_eq!(formats::format_timestamp(0), "00:00:00");
}

#[test]
fn test_format_timestamp_noon() {
    assert_eq!(formats::format_timestamp(43200), "12:00:00");
}

#[test]
fn test_format_timestamp_specific() {
    assert_eq!(formats::format_timestamp(3661), "01:01:01");
}

#[test]
fn test_supported_formats() {
    let fmts = formats::supported_formats();
    assert!(fmts.contains(&"csv"));
    assert!(fmts.contains(&"json"));
}

#[test]
fn test_export_filename() {
    let name = formats::export_filename("Harbor Gauge", "csv");
    assert!(name.contains("csv"));
    assert!(name.contains("_export"));
}

#[test]
fn test_export_filename_special_chars() {
    let name = formats::export_filename("test/gauge", "json");
    assert!(!name.contains('/'));
}

#[test]
fn test_serialize_readings_empty() {
    let readings: Vec<Reading> = vec![];
    let result = serializer::serialize_readings(&readings);
    assert!(result.contains("id,sensor_id,value,note"));
}

#[test]
fn test_serialize_readings_with_data() {
    let mut r = Reading::new(1, 2.5, "x");
    r.set_id(1);
    let result = serializer::serialize_readings(&[r]);
    assert!(result.contains("id,sensor_id,value,note"));
    assert!(result.contains("2.5"));
}

#[test]
fn test_serialize_sensor() {
    let s = serializer::serialize_sensor(1, "Gauge", "tide");
    assert!(s.contains("sensor_id=1"));
    assert!(s.contains("name=Gauge"));
    assert!(s.contains("kind=tide"));
}

#[test]
fn test_serialize_station_summary() {
    let s = serializer::serialize_station_summary(3, 10, "0.4.2");
    assert!(s.contains("sensors=3"));
    assert!(s.contains("readings=10"));
    assert!(s.contains("version=0.4.2"));
}

#[test]
fn test_deserialize_value_valid() {
    assert!((serializer::deserialize_value("3.14").unwrap() - 3.14).abs() < 1e-9);
}

#[test]
fn test_deserialize_value_invalid() {
    assert!(serializer::deserialize_value("abc").is_err());
}

#[test]
fn test_deserialize_value_whitespace() {
    assert!((serializer::deserialize_value("  2.5  ").unwrap() - 2.5).abs() < 1e-9);
}

#[test]
fn test_csv_escape_plain() {
    assert_eq!(serializer::csv_escape("hello"), "hello");
}

#[test]
fn test_csv_escape_comma() {
    let result = serializer::csv_escape("a,b");
    assert!(result.starts_with('"'));
    assert!(result.ends_with('"'));
}

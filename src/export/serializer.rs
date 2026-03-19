use crate::export::formats;
use crate::reading::Reading;

/// Serialize a slice of readings into CSV format.
pub fn serialize_readings(readings: &[Reading]) -> String {
    let header = formats::format_header(&["id", "sensor_id", "value", "note"]);
    let mut lines = vec![header];
    for r in readings {
        lines.push(formats::to_csv_line(r));
    }
    lines.join("\n")
}

/// Serialize sensor info as a key-value block.
pub fn serialize_sensor(id: u32, name: &str, kind: &str) -> String {
    format!("sensor_id={}\nname={}\nkind={}", id, name, kind)
}

/// Serialize a station summary from counts.
pub fn serialize_station_summary(
    sensor_count: usize,
    reading_count: usize,
    version: &str,
) -> String {
    format!(
        "station_summary\nsensors={}\nreadings={}\nversion={}",
        sensor_count, reading_count, version
    )
}

/// Attempt to parse a string as f64.
pub fn deserialize_value(s: &str) -> Result<f64, String> {
    s.trim().parse::<f64>().map_err(|e| format!("parse error: {}", e))
}

/// Escape special characters in a string for CSV output.
pub fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        let escaped = s.replace('"', "\"\"");
        format!("\"{}\"", escaped)
    } else {
        s.to_string()
    }
}

use crate::reading::Reading;

/// Format a reading as a CSV line: id,sensor_id,value,note
pub fn to_csv_line(reading: &Reading) -> String {
    format!("{},{},{:.4},{}", reading.id(), reading.sensor_id(), reading.value(), reading.note())
}

/// Format a reading as a JSON-like string.
pub fn to_json_value(reading: &Reading) -> String {
    format!(
        "{{\"id\":{},\"sensor_id\":{},\"value\":{:.4},\"note\":\"{}\"}}",
        reading.id(),
        reading.sensor_id(),
        reading.value(),
        reading.note()
    )
}

/// Format a CSV header line from field names.
pub fn format_header(fields: &[&str]) -> String {
    fields.join(",")
}

/// Format a timestamp from seconds since epoch as HH:MM:SS.
pub fn format_timestamp(secs: u64) -> String {
    let hours = (secs / 3600) % 24;
    let minutes = (secs % 3600) / 60;
    let seconds = secs % 60;
    format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
}

/// Supported export format names.
pub fn supported_formats() -> Vec<&'static str> {
    vec!["csv", "json", "xml", "tsv"]
}

/// Generate a filename from sensor name and format.
pub fn export_filename(sensor_name: &str, format: &str) -> String {
    let clean: String = sensor_name.chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect();
    format!("{}_{}.{}", clean, "export", format)
}

use crate::reading::Reading;

/// Format a float value with the given number of decimal places.
pub fn format_value(v: f64, decimals: usize) -> String {
    format!("{:.prec$}", v, prec = decimals)
}

/// Format a sensor info line: "[id] name (kind)".
pub fn format_sensor_line(id: u32, name: &str, kind: &str) -> String {
    format!("[{}] {} ({})", id, name, kind)
}

/// Format a reading info line.
pub fn format_reading_line(reading: &Reading) -> String {
    format!(
        "R{}: sensor={} val={:.4} note={}",
        reading.id(),
        reading.sensor_id(),
        reading.value(),
        reading.note()
    )
}

/// Truncate a string to a maximum length, appending "..." if truncated.
pub fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len { return s.to_string(); }
    if max_len <= 3 { return s[..max_len].to_string(); }
    format!("{}...", &s[..max_len - 3])
}

/// Pad a string on the right to a given width.
pub fn pad_right(s: &str, width: usize) -> String {
    format!("{:<width$}", s, width = width)
}

/// Format a table row from cells with given column widths.
pub fn format_table_row(cells: &[&str], widths: &[usize]) -> String {
    cells.iter()
        .zip(widths.iter())
        .map(|(c, w)| pad_right(c, *w))
        .collect::<Vec<_>>()
        .join(" | ")
}

/// Create a separator line for a table.
pub fn table_separator(widths: &[usize]) -> String {
    widths.iter()
        .map(|w| "-".repeat(*w))
        .collect::<Vec<_>>()
        .join("-+-")
}

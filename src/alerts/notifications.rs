/// Format a single alert entry as a display string.
pub fn format_alert(sensor_name: &str, value: f64, severity: u32) -> String {
    let icon = match severity {
        0 => "[ ]",
        1 => "[!]",
        2 => "[!!]",
        _ => "[!!!]",
    };
    format!("{} {} = {:.2} (severity {})", icon, sensor_name, value, severity)
}

/// Build a full report from a list of (sensor_name, value, severity) tuples.
pub fn build_report(alerts: &[(&str, f64, u32)]) -> String {
    let mut lines = Vec::new();
    lines.push(format!("=== Alert Report ({} alerts) ===", alerts.len()));
    for (name, value, severity) in alerts {
        lines.push(format_alert(name, *value, *severity));
    }
    lines.push(String::from("=== End Report ==="));
    lines.join("\n")
}

/// Filter alerts to only those at or above a minimum severity.
pub fn filter_by_severity<'a>(
    alerts: &'a [(&'a str, f64, u32)],
    min_severity: u32,
) -> Vec<&'a (&'a str, f64, u32)> {
    alerts.iter().filter(|(_, _, s)| *s >= min_severity).collect()
}

/// Count alerts by severity level, returning (info, warn, alert, critical).
pub fn summary_counts(alerts: &[(&str, f64, u32)]) -> (usize, usize, usize, usize) {
    let mut info = 0;
    let mut warn = 0;
    let mut alert = 0;
    let mut critical = 0;
    for (_, _, severity) in alerts {
        match severity {
            0 => info += 1,
            1 => warn += 1,
            2 => alert += 1,
            _ => critical += 1,
        }
    }
    (info, warn, alert, critical)
}

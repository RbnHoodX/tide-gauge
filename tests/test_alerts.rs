use tide_gauge::alerts::thresholds;
use tide_gauge::alerts::notifications;

#[test]
fn test_check_level_high() {
    assert_eq!(thresholds::check_level(3.0, 2.0, -1.5), "high");
}

#[test]
fn test_check_level_low() {
    assert_eq!(thresholds::check_level(-2.0, 2.0, -1.5), "low");
}

#[test]
fn test_check_level_normal() {
    assert_eq!(thresholds::check_level(0.5, 2.0, -1.5), "normal");
}

#[test]
fn test_check_level_boundary_high() {
    assert_eq!(thresholds::check_level(2.0, 2.0, -1.5), "high");
}

#[test]
fn test_check_level_boundary_low() {
    assert_eq!(thresholds::check_level(-1.5, 2.0, -1.5), "low");
}

#[test]
fn test_alert_severity_none() {
    assert_eq!(thresholds::alert_severity(0.1, &[1.0, 2.0, 3.0]), 0);
}

#[test]
fn test_alert_severity_warn() {
    assert_eq!(thresholds::alert_severity(1.5, &[1.0, 2.0, 3.0]), 1);
}

#[test]
fn test_alert_severity_critical() {
    assert_eq!(thresholds::alert_severity(5.0, &[1.0, 2.0, 3.0]), 3);
}

#[test]
fn test_consecutive_exceedances() {
    let vals = [0.1, 2.0, 3.0, 4.0, 0.5, 2.0];
    assert_eq!(thresholds::consecutive_exceedances(&vals, 1.0), 3);
}

#[test]
fn test_consecutive_exceedances_none() {
    assert_eq!(thresholds::consecutive_exceedances(&[0.1, 0.2, 0.3], 1.0), 0);
}

#[test]
fn test_alert_message_info() {
    let msg = thresholds::alert_message("Gauge", 0.5, 0);
    assert!(msg.contains("INFO"));
    assert!(msg.contains("Gauge"));
}

#[test]
fn test_alert_message_critical() {
    let msg = thresholds::alert_message("Buoy", 5.0, 3);
    assert!(msg.contains("CRITICAL"));
}

#[test]
fn test_format_alert_low() {
    let s = notifications::format_alert("Gauge A", 0.5, 0);
    assert!(s.contains("[ ]"));
    assert!(s.contains("Gauge A"));
}

#[test]
fn test_format_alert_high() {
    let s = notifications::format_alert("Buoy", 3.0, 3);
    assert!(s.contains("[!!!]"));
}

#[test]
fn test_build_report() {
    let alerts = vec![("A", 1.0, 1u32), ("B", 2.0, 2u32)];
    let report = notifications::build_report(&alerts);
    assert!(report.contains("Alert Report"));
    assert!(report.contains("2 alerts"));
    assert!(report.contains("End Report"));
}

#[test]
fn test_build_report_empty() {
    let alerts: Vec<(&str, f64, u32)> = vec![];
    let report = notifications::build_report(&alerts);
    assert!(report.contains("0 alerts"));
}

#[test]
fn test_filter_by_severity() {
    let alerts = vec![("A", 1.0, 0u32), ("B", 2.0, 2u32), ("C", 3.0, 1u32)];
    let filtered = notifications::filter_by_severity(&alerts, 2);
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].0, "B");
}

#[test]
fn test_filter_by_severity_all() {
    let alerts = vec![("A", 1.0, 3u32), ("B", 2.0, 3u32)];
    let filtered = notifications::filter_by_severity(&alerts, 0);
    assert_eq!(filtered.len(), 2);
}

#[test]
fn test_summary_counts() {
    let alerts = vec![
        ("A", 1.0, 0u32), ("B", 2.0, 1u32), ("C", 3.0, 2u32),
        ("D", 4.0, 3u32), ("E", 5.0, 0u32),
    ];
    let (info, warn, alert, critical) = notifications::summary_counts(&alerts);
    assert_eq!(info, 2);
    assert_eq!(warn, 1);
    assert_eq!(alert, 1);
    assert_eq!(critical, 1);
}

#[test]
fn test_summary_counts_empty() {
    let alerts: Vec<(&str, f64, u32)> = vec![];
    let (i, w, a, c) = notifications::summary_counts(&alerts);
    assert_eq!(i + w + a + c, 0);
}

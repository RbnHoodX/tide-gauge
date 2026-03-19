mod common;

use tide_gauge::station::Station;
use tide_gauge::analysis::metrics;
use tide_gauge::analysis::trends;
use tide_gauge::calibration::offsets;
use tide_gauge::calibration::corrections;
use tide_gauge::alerts::thresholds;
use tide_gauge::alerts::notifications;
use tide_gauge::export::formats;
use tide_gauge::export::serializer;
use tide_gauge::tides::predictions;
use tide_gauge::tides::harmonics;
use tide_gauge::utils::validation;
use tide_gauge::config;

#[test]
fn test_full_workflow() {
    let mut st = Station::new();
    let sid = st.create_sensor("Main Gauge", "tide");
    st.record(sid, 1.0, "morning").unwrap();
    st.record(sid, 1.5, "mid").unwrap();
    st.record(sid, 2.0, "peak").unwrap();
    st.record(sid, 1.2, "ebb").unwrap();
    let values: Vec<f64> = st.log().entries_for(sid).iter().map(|r| r.value()).collect();
    let avg = metrics::mean(&values);
    assert!((avg - 1.425).abs() < 1e-9);
    let trend = trends::classify_trend(&values);
    assert!(trend == "rising" || trend == "stable" || trend == "falling");
}

#[test]
fn test_station_with_calibration() {
    let mut st = Station::new();
    let sid = st.create_sensor("Calibrated", "tide");
    st.record(sid, 1.0, "").unwrap();
    st.record(sid, 2.0, "").unwrap();
    st.record(sid, 3.0, "").unwrap();
    let values: Vec<f64> = st.log().entries_for(sid).iter().map(|r| r.value()).collect();
    let calibrated = offsets::apply_offset(&values, 0.1);
    assert!((calibrated[0] - 1.1).abs() < 1e-9);
    let corrected = corrections::temperature_correction(calibrated[0], 20.0);
    assert!(corrected > 1.1);
}

#[test]
fn test_station_with_alerts() {
    let mut st = Station::new();
    let sid = st.create_sensor("Alert Gauge", "tide");
    st.record(sid, 0.5, "normal").unwrap();
    st.record(sid, 2.5, "high").unwrap();
    st.record(sid, -2.0, "low").unwrap();
    let values: Vec<f64> = st.log().entries_for(sid).iter().map(|r| r.value()).collect();
    let mut alerts = Vec::new();
    for v in &values {
        let level = thresholds::check_level(*v, config::ALERT_HIGH, config::ALERT_LOW);
        if level != "normal" {
            let sev = thresholds::alert_severity(*v, &[1.0, 2.0, 3.0]);
            alerts.push(("Alert Gauge", *v, sev));
        }
    }
    assert_eq!(alerts.len(), 2);
    let report = notifications::build_report(&alerts);
    assert!(report.contains("Alert Report"));
}

#[test]
fn test_station_export() {
    let st = common::create_sample_station();
    let csv = serializer::serialize_readings(st.entries());
    assert!(csv.contains("id,sensor_id,value,note"));
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines.len(), 8); // header + 7 readings
}

#[test]
fn test_station_export_json() {
    let st = common::create_sample_station();
    for entry in st.entries() {
        let json = formats::to_json_value(entry);
        assert!(json.starts_with('{'));
        assert!(json.ends_with('}'));
    }
}

#[test]
fn test_station_analysis() {
    let st = common::create_sample_station();
    let values: Vec<f64> = st.entries().iter().map(|r| r.value()).collect();
    let (lo, hi) = metrics::min_max(&values);
    assert!(lo <= hi);
    let spread = metrics::range_spread(&values);
    assert!(spread > 0.0);
    let sd = metrics::std_dev(&values);
    assert!(sd > 0.0);
}

#[test]
fn test_tidal_prediction_workflow() {
    let current = 1.5;
    let rate = 0.3;
    let high = predictions::predict_next_high(current, rate);
    assert!(high > current);
    let range = predictions::tidal_range(high, 0.0);
    let classification = predictions::classify_tide(range);
    assert!(!classification.is_empty());
}

#[test]
fn test_harmonic_prediction() {
    let mut values = Vec::new();
    for i in 0..24 {
        let t = i as f64;
        values.push(harmonics::combined_harmonic(t));
    }
    let amp = harmonics::harmonic_amplitude(&values);
    assert!(amp > 0.0);
}

#[test]
fn test_validation_in_workflow() {
    assert!(validation::validate_sensor_data("Gauge", "tide").is_ok());
    assert!(validation::validate_reading_data(1, 1.5).is_ok());
    assert!(validation::validate_sensor_data("", "tide").is_err());
    assert!(validation::validate_reading_data(0, 1.0).is_err());
}

#[test]
fn test_config_constants() {
    assert_eq!(config::VERSION, "0.4.2");
    assert_eq!(config::MAX_SENSORS, 500);
    assert!(config::supported_kinds().contains(&"tide"));
}

#[test]
fn test_moving_average_on_station_data() {
    let st = common::create_sample_station();
    let values: Vec<f64> = st.entries().iter().map(|r| r.value()).collect();
    let ma = trends::moving_average(&values, 3);
    assert!(!ma.is_empty());
    assert_eq!(ma.len(), values.len() - 2);
}

#[test]
fn test_station_summary_export() {
    let st = common::create_sample_station();
    let summary = serializer::serialize_station_summary(
        st.sensors().len(),
        st.entries().len(),
        config::VERSION,
    );
    assert!(summary.contains("sensors=3"));
    assert!(summary.contains("readings=7"));
}

#[test]
fn test_calibration_chain() {
    let raw = vec![1.0, 2.0, 3.0];
    let offset_applied = offsets::apply_offset(&raw, 0.05);
    let datum_applied: Vec<f64> = offset_applied.iter()
        .map(|v| offsets::datum_correction(*v, 0.87))
        .collect();
    let temp_corrected: Vec<f64> = datum_applied.iter()
        .map(|v| corrections::temperature_correction(*v, 20.0))
        .collect();
    assert_eq!(temp_corrected.len(), 3);
    for v in &temp_corrected {
        assert!(v.is_finite());
    }
}

#[test]
fn test_alert_chain() {
    let values = vec![0.5, 1.0, 2.5, 3.5, -2.0];
    let mut alert_list = Vec::new();
    for v in &values {
        let sev = thresholds::alert_severity(*v, &[1.0, 2.0, 3.0]);
        if sev > 0 {
            alert_list.push(("Gauge", *v, sev));
        }
    }
    assert!(alert_list.len() >= 2);
    let (_, _, _, crit) = notifications::summary_counts(&alert_list);
    assert!(crit >= 0);
}

#[test]
fn test_spring_neap_tidal_range() {
    let spring_factor = predictions::spring_neap_factor(1);
    let neap_factor = predictions::spring_neap_factor(8);
    assert!(spring_factor != neap_factor);
}

#[test]
fn test_end_to_end_record_analyze_export() {
    let mut st = Station::new();
    let s1 = st.create_sensor("Pier Gauge", "tide");
    let s2 = st.create_sensor("Breakwater", "wave");
    for i in 0..10 {
        let v = (i as f64) * 0.3;
        st.record(s1, v, "auto").unwrap();
    }
    for i in 0..5 {
        let v = (i as f64) * 0.2;
        st.record(s2, v, "auto").unwrap();
    }
    let s1_vals: Vec<f64> = st.log().entries_for(s1).iter().map(|r| r.value()).collect();
    assert_eq!(s1_vals.len(), 10);
    let avg = metrics::mean(&s1_vals);
    assert!(avg > 0.0);
    let csv = serializer::serialize_readings(st.entries());
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines.len(), 16); // header + 15 readings
    let trend = trends::classify_trend(&s1_vals);
    assert_eq!(trend, "rising");
}

#[test]
fn test_multi_sensor_water_levels() {
    let st = common::create_sample_station();
    let total_s1 = st.water_level(1);
    let total_s2 = st.water_level(2);
    let total_s3 = st.water_level(3);
    assert!(total_s1 > 0.0);
    assert!(total_s2 > 0.0);
    assert!(total_s3 > 0.0);
}

#[test]
fn test_peak_detection_workflow() {
    let mut st = Station::new();
    let sid = st.create_sensor("Wave Gauge", "wave");
    let wave_data = [0.0, 0.5, 1.2, 0.8, 0.3, 0.9, 1.5, 0.7, 0.2];
    for v in &wave_data {
        st.record(sid, *v, "").unwrap();
    }
    let values: Vec<f64> = st.log().entries_for(sid).iter().map(|r| r.value()).collect();
    let peaks = trends::detect_peaks(&values, 1.0);
    assert!(!peaks.is_empty());
}

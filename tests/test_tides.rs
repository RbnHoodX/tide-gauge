use tide_gauge::tides::predictions;
use tide_gauge::tides::harmonics;

#[test]
fn test_predict_next_high_rising() {
    let h = predictions::predict_next_high(1.0, 0.5);
    assert!(h > 1.0);
}

#[test]
fn test_predict_next_high_falling() {
    let h = predictions::predict_next_high(2.0, -0.5);
    assert!((h - 2.0).abs() < 1e-9);
}

#[test]
fn test_predict_next_low_falling() {
    let l = predictions::predict_next_low(1.0, -0.5);
    assert!(l < 1.0);
}

#[test]
fn test_predict_next_low_rising() {
    let l = predictions::predict_next_low(0.5, 0.5);
    assert!((l - 0.5).abs() < 1e-9);
}

#[test]
fn test_tidal_range() {
    assert!((predictions::tidal_range(3.0, 0.5) - 2.5).abs() < 1e-9);
}

#[test]
fn test_tidal_range_negative() {
    assert!((predictions::tidal_range(1.0, -0.5) - 1.5).abs() < 1e-9);
}

#[test]
fn test_classify_tide_micro() {
    assert_eq!(predictions::classify_tide(0.3), "micro");
}

#[test]
fn test_classify_tide_meso() {
    assert_eq!(predictions::classify_tide(1.5), "meso");
}

#[test]
fn test_classify_tide_macro() {
    assert_eq!(predictions::classify_tide(3.0), "macro");
}

#[test]
fn test_classify_tide_hyper() {
    assert_eq!(predictions::classify_tide(5.0), "hyper");
}

#[test]
fn test_spring_neap_factor_range() {
    for day in 1..=30 {
        let f = predictions::spring_neap_factor(day);
        assert!(f > 0.5 && f < 1.5);
    }
}

#[test]
fn test_reference_ranges() {
    let refs = predictions::reference_ranges();
    assert!(refs.len() >= 4);
    assert_eq!(refs[0].0, "Boston");
}

#[test]
fn test_m2_component_zero() {
    assert!((harmonics::m2_component(0.0) - 0.0).abs() < 1e-9);
}

#[test]
fn test_m2_component_periodic() {
    let v1 = harmonics::m2_component(0.0);
    let v2 = harmonics::m2_component(12.4206);
    assert!((v1 - v2).abs() < 0.01);
}

#[test]
fn test_s2_component_zero() {
    assert!((harmonics::s2_component(0.0) - 0.0).abs() < 1e-9);
}

#[test]
fn test_combined_harmonic() {
    let c = harmonics::combined_harmonic(6.0);
    let m = harmonics::m2_component(6.0);
    let s = harmonics::s2_component(6.0);
    assert!((c - (m + s)).abs() < 1e-9);
}

#[test]
fn test_harmonic_amplitude_constant() {
    assert!((harmonics::harmonic_amplitude(&[1.0, 1.0, 1.0]) - 0.0).abs() < 1e-9);
}

#[test]
fn test_harmonic_amplitude_varying() {
    let amp = harmonics::harmonic_amplitude(&[0.0, 1.0, 0.0, -1.0]);
    assert!(amp > 0.0);
}

#[test]
fn test_harmonic_amplitude_empty() {
    assert!((harmonics::harmonic_amplitude(&[]) - 0.0).abs() < 1e-9);
}

#[test]
fn test_phase_angle_short() {
    assert!((harmonics::phase_angle(&[1.0]) - 0.0).abs() < 1e-9);
}

#[test]
fn test_phase_angle_crossing() {
    let vals = [-1.0, -0.5, 0.5, 1.0, 0.5, -0.5, -1.0];
    let angle = harmonics::phase_angle(&vals);
    assert!(angle >= 0.0 && angle <= 360.0);
}

#[test]
fn test_constituent_table() {
    let table = harmonics::constituent_table();
    assert!(table.len() >= 5);
    assert_eq!(table[0].0, "M2");
}

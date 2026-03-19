use tide_gauge::calibration::offsets;
use tide_gauge::calibration::corrections;

#[test]
fn test_apply_offset_positive() {
    let result = offsets::apply_offset(&[1.0, 2.0, 3.0], 0.5);
    assert!((result[0] - 1.5).abs() < 1e-9);
    assert!((result[2] - 3.5).abs() < 1e-9);
}

#[test]
fn test_apply_offset_negative() {
    let result = offsets::apply_offset(&[5.0], -2.0);
    assert!((result[0] - 3.0).abs() < 1e-9);
}

#[test]
fn test_apply_offset_zero() {
    let result = offsets::apply_offset(&[1.0, 2.0], 0.0);
    assert!((result[0] - 1.0).abs() < 1e-9);
}

#[test]
fn test_apply_offset_empty() {
    let result = offsets::apply_offset(&[], 1.0);
    assert!(result.is_empty());
}

#[test]
fn test_datum_correction() {
    assert!((offsets::datum_correction(5.0, 2.0) - 3.0).abs() < 1e-9);
}

#[test]
fn test_datum_correction_zero() {
    assert!((offsets::datum_correction(3.0, 0.0) - 3.0).abs() < 1e-9);
}

#[test]
fn test_batch_calibrate() {
    let vals = [1.0, 2.0, 3.0];
    let offs = [0.1, 0.2, 0.3];
    let result = offsets::batch_calibrate(&vals, &offs);
    assert_eq!(result.len(), 3);
    assert!((result[0] - 1.1).abs() < 1e-9);
    assert!((result[2] - 3.3).abs() < 1e-9);
}

#[test]
fn test_batch_calibrate_mismatched() {
    let result = offsets::batch_calibrate(&[1.0, 2.0, 3.0], &[0.1]);
    assert_eq!(result.len(), 1);
}

#[test]
fn test_zero_drift() {
    let result = offsets::zero_drift(&[5.0, 5.1, 4.9, 5.2]);
    assert!((result[0] - 0.0).abs() < 1e-9);
    assert!((result[1] - 0.1).abs() < 1e-9);
}

#[test]
fn test_zero_drift_empty() {
    assert!(offsets::zero_drift(&[]).is_empty());
}

#[test]
fn test_standard_datums() {
    let datums = offsets::standard_datums();
    assert!(datums.len() >= 5);
    assert_eq!(datums[0].0, "MLLW");
}

#[test]
fn test_lookup_datum_found() {
    assert!(offsets::lookup_datum("MSL").is_some());
}

#[test]
fn test_lookup_datum_missing() {
    assert!(offsets::lookup_datum("FAKE").is_none());
}

#[test]
fn test_temperature_correction_standard() {
    let v = corrections::temperature_correction(1.0, 15.0);
    assert!((v - 1.0).abs() < 1e-9);
}

#[test]
fn test_temperature_correction_warm() {
    let v = corrections::temperature_correction(1.0, 25.0);
    assert!(v > 1.0);
}

#[test]
fn test_pressure_correction_standard() {
    let v = corrections::pressure_correction(1.0, 1013.25);
    assert!((v - 1.0).abs() < 1e-6);
}

#[test]
fn test_pressure_correction_low() {
    let v = corrections::pressure_correction(1.0, 1000.0);
    assert!(v > 1.0);
}

#[test]
fn test_seasonal_adjustment() {
    let v1 = corrections::seasonal_adjustment(1.0, 3);
    let v7 = corrections::seasonal_adjustment(1.0, 9);
    assert!((v1 - v7).abs() > 0.0);
}

#[test]
fn test_quality_flag_good() {
    assert_eq!(corrections::quality_flag(5.0, 0.0, 10.0), "good");
}

#[test]
fn test_quality_flag_bad() {
    assert_eq!(corrections::quality_flag(15.0, 0.0, 10.0), "bad");
}

#[test]
fn test_quality_flag_suspect() {
    assert_eq!(corrections::quality_flag(0.5, 0.0, 10.0), "suspect");
}

#[test]
fn test_correction_table() {
    let table = corrections::correction_table();
    assert!(table.len() >= 4);
    assert_eq!(table[0].0, "tide");
}

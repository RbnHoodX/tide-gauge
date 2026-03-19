use tide_gauge::analysis::metrics;
use tide_gauge::analysis::trends;

#[test]
fn test_mean_basic() {
    assert!((metrics::mean(&[1.0, 2.0, 3.0]) - 2.0).abs() < 1e-9);
}

#[test]
fn test_mean_empty() {
    assert!((metrics::mean(&[]) - 0.0).abs() < 1e-9);
}

#[test]
fn test_mean_single() {
    assert!((metrics::mean(&[5.0]) - 5.0).abs() < 1e-9);
}

#[test]
fn test_std_dev_uniform() {
    assert!((metrics::std_dev(&[3.0, 3.0, 3.0]) - 0.0).abs() < 1e-9);
}

#[test]
fn test_std_dev_known() {
    let vals = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
    let sd = metrics::std_dev(&vals);
    assert!((sd - 2.0).abs() < 0.01);
}

#[test]
fn test_std_dev_empty() {
    assert!((metrics::std_dev(&[]) - 0.0).abs() < 1e-9);
}

#[test]
fn test_min_max_basic() {
    let (lo, hi) = metrics::min_max(&[3.0, 1.0, 4.0, 1.5, 9.0]);
    assert!((lo - 1.0).abs() < 1e-9);
    assert!((hi - 9.0).abs() < 1e-9);
}

#[test]
fn test_min_max_empty() {
    let (lo, hi) = metrics::min_max(&[]);
    assert!((lo - 0.0).abs() < 1e-9);
    assert!((hi - 0.0).abs() < 1e-9);
}

#[test]
fn test_percentile_median() {
    let p = metrics::percentile(&[1.0, 2.0, 3.0, 4.0, 5.0], 50.0);
    assert!((p - 3.0).abs() < 1e-9);
}

#[test]
fn test_percentile_extremes() {
    let vals = [10.0, 20.0, 30.0, 40.0, 50.0];
    assert!((metrics::percentile(&vals, 0.0) - 10.0).abs() < 1e-9);
    assert!((metrics::percentile(&vals, 100.0) - 50.0).abs() < 1e-9);
}

#[test]
fn test_range_spread() {
    assert!((metrics::range_spread(&[1.0, 5.0, 3.0]) - 4.0).abs() < 1e-9);
}

#[test]
fn test_count_above() {
    assert_eq!(metrics::count_above(&[1.0, 2.0, 3.0, 4.0], 2.5), 2);
}

#[test]
fn test_count_below() {
    assert_eq!(metrics::count_below(&[1.0, 2.0, 3.0, 4.0], 2.5), 2);
}

#[test]
fn test_count_above_none() {
    assert_eq!(metrics::count_above(&[1.0, 2.0], 10.0), 0);
}

#[test]
fn test_moving_average_basic() {
    let ma = trends::moving_average(&[1.0, 2.0, 3.0, 4.0, 5.0], 3);
    assert_eq!(ma.len(), 3);
    assert!((ma[0] - 2.0).abs() < 1e-9);
    assert!((ma[1] - 3.0).abs() < 1e-9);
    assert!((ma[2] - 4.0).abs() < 1e-9);
}

#[test]
fn test_moving_average_window_too_large() {
    let ma = trends::moving_average(&[1.0, 2.0], 5);
    assert!(ma.is_empty());
}

#[test]
fn test_moving_average_zero_window() {
    let ma = trends::moving_average(&[1.0, 2.0], 0);
    assert!(ma.is_empty());
}

#[test]
fn test_rate_of_change() {
    let roc = trends::rate_of_change(&[1.0, 3.0, 2.0, 5.0]);
    assert_eq!(roc.len(), 3);
    assert!((roc[0] - 2.0).abs() < 1e-9);
    assert!((roc[1] - (-1.0)).abs() < 1e-9);
    assert!((roc[2] - 3.0).abs() < 1e-9);
}

#[test]
fn test_rate_of_change_single() {
    assert!(trends::rate_of_change(&[1.0]).is_empty());
}

#[test]
fn test_detect_peaks() {
    let vals = [0.0, 1.0, 3.0, 1.0, 0.5, 2.5, 0.0];
    let peaks = trends::detect_peaks(&vals, 2.0);
    assert_eq!(peaks, vec![2, 5]);
}

#[test]
fn test_detect_peaks_none() {
    let vals = [0.0, 0.5, 0.3];
    assert!(trends::detect_peaks(&vals, 2.0).is_empty());
}

#[test]
fn test_classify_trend_rising() {
    assert_eq!(trends::classify_trend(&[1.0, 1.1, 2.0, 2.5, 3.0, 3.5]), "rising");
}

#[test]
fn test_classify_trend_falling() {
    assert_eq!(trends::classify_trend(&[5.0, 4.5, 4.0, 2.0, 1.5, 1.0]), "falling");
}

#[test]
fn test_classify_trend_stable() {
    assert_eq!(trends::classify_trend(&[1.0, 1.01, 0.99, 1.0, 1.01, 0.99]), "stable");
}

#[test]
fn test_classify_trend_short() {
    assert_eq!(trends::classify_trend(&[1.0]), "stable");
}

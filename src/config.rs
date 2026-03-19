pub const VERSION: &str = "0.4.2";
pub const MAX_SENSORS: usize = 500;
pub const DEFAULT_KIND: &str = "tide";
pub const ALERT_HIGH: f64 = 2.0;
pub const ALERT_LOW: f64 = -1.5;
pub const DATUM_OFFSET: f64 = 0.0;
pub const SAMPLE_RATE_HZ: f64 = 1.0;

pub fn supported_kinds() -> Vec<&'static str> {
    vec!["tide", "wave", "current", "pressure", "temperature"]
}

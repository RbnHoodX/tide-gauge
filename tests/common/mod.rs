use tide_gauge::station::Station;

/// Create an empty station with no sensors or readings.
pub fn create_empty_station() -> Station {
    Station::new()
}

/// Create a sample station with 3 sensors and some readings.
pub fn create_sample_station() -> Station {
    let mut st = Station::new();
    let s1 = st.create_sensor("Harbor Gauge", "tide");
    let s2 = st.create_sensor("Offshore Buoy", "wave");
    let s3 = st.create_sensor("Channel Probe", "current");
    st.record(s1, 1.5, "morning high").unwrap();
    st.record(s1, 0.8, "afternoon ebb").unwrap();
    st.record(s1, 1.2, "evening rise").unwrap();
    st.record(s2, 0.6, "calm swell").unwrap();
    st.record(s2, 1.1, "building waves").unwrap();
    st.record(s3, 0.3, "slack current").unwrap();
    st.record(s3, 0.9, "flood current").unwrap();
    st
}

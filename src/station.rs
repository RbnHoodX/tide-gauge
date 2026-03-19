use crate::reading::{Reading, ReadingLog};
use crate::sensor::Sensor;
use std::collections::HashMap;

pub struct Station {
    sensors: HashMap<u32, Sensor>,
    log: ReadingLog,
    counter: u32,
}

impl Station {
    pub fn new() -> Self { Station { sensors: HashMap::new(), log: ReadingLog::new(), counter: 0 } }
    pub fn create_sensor(&mut self, name: &str, kind: &str) -> u32 {
        self.counter += 1;
        let mut s = Sensor::new(name, kind);
        s.set_id(self.counter);
        let id = s.id();
        self.sensors.insert(id, s);
        id
    }
    pub fn get_sensor(&self, id: u32) -> Option<&Sensor> { self.sensors.get(&id) }
    pub fn sensors(&self) -> Vec<&Sensor> { self.sensors.values().collect() }
    pub fn record(&mut self, sensor_id: u32, value: f64, note: &str) -> Result<u32, String> {
        if !self.sensors.contains_key(&sensor_id) { return Err(format!("sensor {} not found", sensor_id)); }
        if value.is_nan() { return Err("value must not be NaN".to_string()); }
        let r = Reading::new(sensor_id, value, note);
        let recorded = self.log.record(r);
        Ok(recorded.id())
    }
    pub fn entries(&self) -> &[crate::reading::Reading] { self.log.entries() }
    pub fn log(&self) -> &ReadingLog { &self.log }
    pub fn water_level(&self, sensor_id: u32) -> f64 { self.log.total_for(sensor_id) }
}

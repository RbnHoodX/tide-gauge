#[derive(Debug, Clone)]
pub struct Reading {
    id: u32,
    sensor_id: u32,
    value: f64,
    note: String,
}

impl Reading {
    pub fn new(sensor_id: u32, value: f64, note: &str) -> Self {
        Reading { id: 0, sensor_id, value, note: note.to_string() }
    }
    pub fn id(&self) -> u32 { self.id }
    pub fn set_id(&mut self, id: u32) { self.id = id; }
    pub fn sensor_id(&self) -> u32 { self.sensor_id }
    pub fn value(&self) -> f64 { self.value }
    pub fn note(&self) -> &str { &self.note }
}

pub struct ReadingLog {
    entries: Vec<Reading>,
    counter: u32,
}

impl ReadingLog {
    pub fn new() -> Self { ReadingLog { entries: Vec::new(), counter: 0 } }
    pub fn record(&mut self, mut reading: Reading) -> &Reading {
        self.counter += 1;
        reading.set_id(self.counter);
        self.entries.push(reading);
        self.entries.last().unwrap()
    }
    pub fn entries(&self) -> &[Reading] { &self.entries }
    pub fn entries_for(&self, sensor_id: u32) -> Vec<&Reading> {
        self.entries.iter().filter(|r| r.sensor_id() == sensor_id).collect()
    }
    pub fn total_for(&self, sensor_id: u32) -> f64 {
        self.entries.iter().filter(|r| r.sensor_id() == sensor_id).map(|r| r.value()).sum()
    }
    pub fn peak_for(&self, sensor_id: u32) -> f64 {
        self.entries.iter().filter(|r| r.sensor_id() == sensor_id)
            .map(|r| r.value()).fold(f64::NEG_INFINITY, f64::max)
    }
    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
}

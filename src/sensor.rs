#[allow(unused_imports)]
use crate::reading::ReadingLog;

#[derive(Debug)]
pub struct Sensor {
    id: u32,
    name: String,
    kind: String,
}

impl Sensor {
    pub fn new(name: &str, kind: &str) -> Self {
        Sensor { id: 0, name: name.to_string(), kind: kind.to_string() }
    }
    pub fn id(&self) -> u32 { self.id }
    pub fn set_id(&mut self, id: u32) { self.id = id; }
    pub fn name(&self) -> &str { &self.name }
    pub fn kind(&self) -> &str { &self.kind }
}

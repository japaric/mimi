use std::thread;
use std::time::Duration;

use crate::config::TEMPO;

#[derive(Clone, Copy)]
pub enum NoteValue {
    // Sixteenth = 1,
    // Eighth = 2,
    Quarter = 4,
    // DottedQuarter = 6,
    Half = 8,
    Whole = 16,
}

impl NoteValue {
    fn to_duration(self) -> Duration {
        Duration::from_secs(60) / TEMPO * self as u32 / Self::Quarter as u32
    }

    pub fn rest(&self) {
        thread::sleep(self.to_duration())
    }
}

use std::thread;
use std::time::Duration;

use crate::types::Time;

pub mod fcfs;

pub struct SchedulerCore {
    pub dt: Time,
}

impl SchedulerCore {
    pub fn new(dt: Time) -> Self {
        Self { dt }
    }

    fn imitate_time(&self) {
        thread::sleep(Duration::from_secs_f64(self.dt));
    }
}

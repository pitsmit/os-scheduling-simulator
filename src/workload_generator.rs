use crate::{config::Config, task::Task, types::Time};

pub struct WorkLoadGenerator {
    time_to_add: Time,
    dt: Time,
    next_id: usize,
}

impl WorkLoadGenerator {
    pub fn new(dt: Time) -> Self {
        Self {
            time_to_add: Config::gen_arrival_time(),
            dt,
            next_id: 0,
        }
    }
}

impl Iterator for WorkLoadGenerator {
    type Item = Task;

    fn next(&mut self) -> Option<Self::Item> {
        self.time_to_add -= self.dt;

        if self.time_to_add <= 0.0 {
            self.time_to_add = Config::gen_arrival_time();

            self.next_id += 1;
            return Some(Task {
                queue_time: 0.0,
                rest_of_serving_time: Config::gen_request_time(),
                id: self.next_id,
            });
        }
        None
    }
}

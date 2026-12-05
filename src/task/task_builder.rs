use super::*;
use crate::config::Config;

pub struct TaskBuilder {
    next_id: usize,
}

impl TaskBuilder {
    pub fn init() -> Self {
        Self { next_id: 0 }
    }

    fn next(&mut self) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn new_task(&mut self) -> Task {
        Task {
            queue_time: 0.0,
            rest_of_serving_time: Config::gen_request_time(),
            id: self.next(),
        }
    }
}

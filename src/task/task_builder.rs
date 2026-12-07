use super::*;
use crate::config::Config;

#[derive(Default)]
pub struct TaskBuilder {
    next_id: usize,
}

impl TaskBuilder {
    pub fn next(&mut self) -> usize {
        self.next_id += 1;
        self.next_id
    }

    pub fn new_task(&mut self) -> Task {
        Task {
            queue_time: 0.0,
            rest_of_serving_time: Config::gen_request_time(),
            id: self.next(),
        }
    }
}

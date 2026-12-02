use crate::config::Config;
use crate::task::Task;

struct IdGenerator {
    next_id: usize,
}

impl IdGenerator {
    fn new() -> Self {
        Self { next_id: 0 }
    }

    fn next(&mut self) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
}

pub struct TaskBuilder {
    id_generator: IdGenerator,
}

impl TaskBuilder {
    pub fn init() -> Self {
        Self {
            id_generator: IdGenerator::new(),
        }
    }

    pub fn new(&mut self) -> Task {
        Task {
            queue_time: 0.0,
            rest_of_serving_time: Config::gen_request_time(),
            id: self.id_generator.next(),
        }
    }
}

use crate::{config::Config, task::Task, task::task_builder::TaskBuilder, types::Time};

pub struct WorkLoadGenerator {
    time_to_add: Time,
    task_builder: TaskBuilder,
}

impl WorkLoadGenerator {
    pub fn new() -> Self {
        Self {
            time_to_add: Config::gen_arrival_time(),
            task_builder: TaskBuilder::init(),
        }
    }

    pub fn its_time_to_generate(&mut self, dt: Time) -> Option<Task> {
        self.time_to_add -= dt;

        if self.time_to_add <= 0.0 {
            self.time_to_add = Config::gen_arrival_time();
            return Some(self.task_builder.new());
        }
        None
    }
}

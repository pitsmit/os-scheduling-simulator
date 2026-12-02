use crate::{config::Config, task::Task, task_builder::TaskBuilder};

pub struct WorkLoadGenerator {
    dt: f64,
    time_to_add: f64,
    task_builder: TaskBuilder,
}

impl WorkLoadGenerator {
    pub fn new(dt: f64) -> Self {
        Self {
            dt,
            time_to_add: Config::gen_arrival_time(),
            task_builder: TaskBuilder::init(),
        }
    }

    pub fn its_time_to_generate(&mut self) -> Option<Task> {
        self.time_to_add -= self.dt;

        if self.time_to_add <= 0.0 {
            self.time_to_add = Config::gen_arrival_time();
            return Some(self.task_builder.new());
        }
        None
    }
}

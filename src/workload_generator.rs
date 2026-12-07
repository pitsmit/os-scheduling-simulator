use crate::{
    config::Config,
    task::{Task, task_builder::TaskBuilder},
    tasks_container::TaskContainer,
    types::Time,
};

pub struct WorkLoadGenerator {
    time_to_add: Time,
    task_builder: TaskBuilder,
}

impl Default for WorkLoadGenerator {
    fn default() -> Self {
        Self {
            time_to_add: Config::gen_arrival_time(),
            task_builder: TaskBuilder::default(),
        }
    }
}

impl WorkLoadGenerator {
    pub fn add_task_if_due(&mut self, storage: &mut TaskContainer<Task>, dt: Time) {
        self.time_to_add -= dt;

        if self.time_to_add <= 0.0 {
            self.time_to_add = Config::gen_arrival_time();
            storage.tasks.push_back(self.task_builder.new_task());
        }
    }
}

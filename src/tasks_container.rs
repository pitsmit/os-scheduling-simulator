use std::collections::VecDeque;

use crate::{task::Task, types::Time};

pub struct TaskContainer {
    pub tasks: VecDeque<Task>,
}

impl TaskContainer {
    pub fn new() -> Self {
        Self {
            tasks: VecDeque::new(),
        }
    }

    pub fn update_queue_times(&mut self, dt: Time) {
        for task in self.tasks.iter_mut().skip(1) {
            task.queue_time += dt;
        }
    }
}

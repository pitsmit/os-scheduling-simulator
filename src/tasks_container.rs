use std::collections::VecDeque;

use crate::{task::task_like::TaskLike, types::Time};
#[derive(Default)]
pub struct TaskContainer<T> {
    pub tasks: VecDeque<T>,
}

impl<T: TaskLike> TaskContainer<T> {
    pub fn new() -> Self {
        Self {
            tasks: VecDeque::new(),
        }
    }

    pub fn update_queue_times(&mut self, dt: Time) {
        for item in self.tasks.iter_mut().skip(1) {
            item.task_mut().queue_time += dt;
        }
    }

    pub fn summarised_serve_time(&self) -> Time {
        self.tasks
            .iter()
            .map(|item| item.task().rest_of_serving_time)
            .sum()
    }
}

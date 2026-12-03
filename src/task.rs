pub mod task_builder;

use crate::types::Time;

pub trait TaskLike {
    fn task(&self) -> &Task;
    fn task_mut(&mut self) -> &mut Task;
}

#[derive(Copy, Clone)]
pub struct Task {
    pub queue_time: Time,
    pub rest_of_serving_time: Time,
    pub id: usize,
}

impl Task {
    pub fn serve(&mut self, dt: Time) {
        self.rest_of_serving_time -= dt;
    }
}

impl TaskLike for Task {
    fn task(&self) -> &Task {
        self
    }

    fn task_mut(&mut self) -> &mut Task {
        self
    }
}

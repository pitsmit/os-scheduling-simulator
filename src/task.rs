pub mod task_builder;
pub mod task_like;

use self::task_like::TaskLike;
use crate::types::Time;

#[derive(Copy, Clone, Default)]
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

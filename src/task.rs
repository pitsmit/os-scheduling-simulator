pub mod task_builder;

use crate::types::Time;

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

pub mod task_like;

use self::task_like::TaskLike;
use crate::types::Time;

#[derive(Copy, Clone, Default)]
pub struct Task {
    pub waiting_for_serve: Time,
    pub rest_of_serve: Time,
    pub id: usize,
}

impl TaskLike for Task {
    fn task(&self) -> &Task {
        self
    }

    fn task_mut(&mut self) -> &mut Task {
        self
    }
}

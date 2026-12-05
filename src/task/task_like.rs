use super::*;

pub trait TaskLike {
    fn task(&self) -> &Task;
    fn task_mut(&mut self) -> &mut Task;
}

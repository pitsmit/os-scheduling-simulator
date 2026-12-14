use crate::{task::Task, tasks_container::TaskContainer};

pub trait Work {
    fn process(&mut self, tasks: &mut TaskContainer<Task>);
}

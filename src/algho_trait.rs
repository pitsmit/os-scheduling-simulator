use crate::{task::Task, tasks_container::TaskContainer, types::Time};

pub trait Work {
    fn process(tasks: &mut TaskContainer<Task>, dt: Time);
}

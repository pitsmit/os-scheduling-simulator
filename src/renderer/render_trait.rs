use crate::{task::Task, tasks_container::TaskContainer};

pub trait Render {
    fn render(&mut self, storage: &TaskContainer<Task>);
}

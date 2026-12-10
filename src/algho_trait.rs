use crate::{task::Task, tasks_container::TaskContainer, types::Time};

pub trait Work {
    fn process(&self, tasks: &mut TaskContainer<Task>);
    fn dt(&self) -> Time;
    fn serve(&self, task: &mut Task) {
        task.rest_of_serving_time -= self.dt();
    }
}

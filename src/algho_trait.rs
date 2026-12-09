use os_scheduling_simulator::{task::Task, tasks_container::TaskContainer, types::Time};

pub trait Work {
    fn process(&mut self, tasks: &mut TaskContainer<Task>, dt: Time);
}

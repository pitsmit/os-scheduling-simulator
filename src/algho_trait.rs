use crate::{task::Task, tasks_container::TaskContainer, types::Time};
use std::thread;
use std::time::Duration;

pub trait Work {
    fn process(&mut self, tasks: &mut TaskContainer<Task>);
    fn dt(&self) -> Time;
    fn imitate_time(&self) {
        thread::sleep(Duration::from_secs_f64(self.dt()));
    }
}

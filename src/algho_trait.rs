use crate::{task::Task, tasks_container::TaskContainer, types::Time};
use std::thread;
use std::time::Duration;

pub trait Work {
    fn process(tasks: &mut TaskContainer<Task>, dt: Time);
    fn imitate_time(dt: Time) {
        thread::sleep(Duration::from_secs_f64(dt));
    }
}

use std::cmp::Ordering;

use crate::{algho_trait::Work, task::Task, tasks_container::TaskContainer, types::Time};

pub struct FCFS {
    pub dt: Time,
}

impl Work for FCFS {
    fn dt(&self) -> Time {
        self.dt
    }

    fn process(&self, tasks: &mut TaskContainer<Task>) {
        let mut dt = self.dt();
        while let Some(current) = tasks.front_mut()
            && dt > 0.0
        {
            dt -= match current.rest_of_serving_time.total_cmp(&dt) {
                Ordering::Greater => {
                    self.serve(current);
                    dt
                }
                _ => tasks.pop_front().unwrap().rest_of_serving_time,
            }
        }
    }
}

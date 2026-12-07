use std::cmp::Ordering;

use crate::scheduler::SchedulerCore;
use crate::task::Task;
use crate::tasks_container::TaskContainer;

pub struct FCFS<'a> {
    core: &'a SchedulerCore,
    pub storage: TaskContainer<Task>,
}

impl<'a> FCFS<'a> {
    pub fn new(core: &'a SchedulerCore) -> Self {
        Self {
            core,
            storage: TaskContainer::default(),
        }
    }

    pub fn step(&mut self) {
        self.process();
        self.storage.update_queue_times(self.core.dt);
        self.core.imitate_time();
    }

    pub fn process(&mut self) {
        let mut dt = self.core.dt;
        while dt >= 0.0 {
            let Some(current) = self.storage.tasks.get_mut(0) else {
                return;
            };
            match current.rest_of_serving_time.total_cmp(&dt) {
                Ordering::Less => {
                    let save = current.rest_of_serving_time;
                    current.serve(dt);
                    self.storage.tasks.pop_front();
                    dt -= save;
                }
                Ordering::Equal => {
                    current.serve(dt);
                    self.storage.tasks.pop_front();
                    break;
                }
                Ordering::Greater => {
                    current.serve(dt);
                    break;
                }
            }
        }
    }
}

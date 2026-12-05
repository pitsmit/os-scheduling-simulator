use std::cmp::Ordering;

use crate::renderer::terminal::TerminalRender;
use crate::scheduler::SchedulerCore;
use crate::task::Task;
use crate::tasks_container::TaskContainer;
use crate::types::Time;
use crate::workload_generator::WorkLoadGenerator;

pub struct FCFS {
    core: SchedulerCore,
    storage: TaskContainer<Task>,
    generator: WorkLoadGenerator,
    renderer: TerminalRender,
}

impl FCFS {
    pub fn new(dt: Time) -> Self {
        Self {
            core: SchedulerCore::new(dt),
            storage: TaskContainer::new(),
            generator: WorkLoadGenerator::default(),
            renderer: TerminalRender::default(),
        }
    }

    pub fn run(&mut self) {
        loop {
            self.process();
            self.storage.update_queue_times(self.core.dt);
            self.generator
                .add_task_if_due(&mut self.storage, self.core.dt);
            self.core.imitate_time();
            self.renderer.render(&self.storage);
        }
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

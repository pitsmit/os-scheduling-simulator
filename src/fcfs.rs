use std::cmp::Ordering;
use std::thread;
use std::time::Duration;

use crate::renderer::terminal::TerminalRender;
use crate::task::Task;
use crate::tasks_container::TaskContainer;
use crate::types::Time;
use crate::workload_generator::WorkLoadGenerator;

pub struct FCFS {
    dt: Time,
    storage: TaskContainer<Task>,
    generator: WorkLoadGenerator,
    renderer: TerminalRender,
}

impl FCFS {
    pub fn new(dt: Time) -> Self {
        Self {
            dt,
            storage: TaskContainer::new(),
            generator: WorkLoadGenerator::new(),
            renderer: TerminalRender::new(),
        }
    }

    fn imitate_time(&self) {
        thread::sleep(Duration::from_secs_f64(self.dt));
    }

    pub fn run(&mut self) {
        loop {
            self.process();
            self.storage.update_queue_times(self.dt);
            self.generator.add_task_if_due(&mut self.storage, self.dt);
            self.imitate_time();
            self.renderer.render(&self.storage);
        }
    }

    pub fn process(&mut self) {
        let mut dt = self.dt;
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

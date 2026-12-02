use std::cmp::Ordering;
use std::collections::VecDeque;
use std::thread;
use std::time::Duration;

use crate::task::Task;
use crate::types::Time;
use crate::workload_generator::WorkLoadGenerator;

pub struct Kernel {
    dt: Time,
    pub tasks: VecDeque<Task>,
    generator: WorkLoadGenerator,
}

impl Kernel {
    pub fn new(dt: Time) -> Self {
        Self {
            dt,
            tasks: VecDeque::new(),
            generator: WorkLoadGenerator::new(),
        }
    }

    fn imitate_time(&self) {
        thread::sleep(Duration::from_secs_f64(self.dt));
    }

    pub fn sync_time(&mut self) {
        self.update_waiting_times();
        if let Some(task) = self.generator.its_time_to_generate(self.dt) {
            self.tasks.push_back(task);
        }
        self.imitate_time();
    }

    fn update_waiting_times(&mut self) {
        for task in self.tasks.iter_mut().skip(1) {
            task.queue_time += self.dt;
        }
    }

    pub fn work(&mut self) {
        let mut dt = self.dt;
        while dt >= 0.0 {
            let Some(current) = self.tasks.get_mut(0) else {
                return;
            };
            match current.rest_of_serving_time.total_cmp(&dt) {
                Ordering::Less => {
                    let save = current.rest_of_serving_time;
                    current.serve(dt);
                    self.tasks.pop_front();
                    dt -= save;
                }
                Ordering::Equal => {
                    current.serve(dt);
                    self.tasks.pop_front();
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

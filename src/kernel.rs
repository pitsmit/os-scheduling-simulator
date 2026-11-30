use std::cmp::Ordering;
use std::collections::VecDeque;
use std::fmt;
use std::thread;
use std::time::Duration;

use crate::color::ColorStorage;
use crate::config::Config;
use crate::task::Task;

pub struct Kernel {
    dt: f64,
    time_to_add: f64,
    tasks: VecDeque<Task>,
    color_storage: ColorStorage,
}

impl fmt::Display for Kernel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, task) in self.tasks.iter().enumerate() {
            let color = self.color_storage.get_color(i);

            write!(
                f,
                "{}[queue: {:.2}, serving: {:.2}]{}",
                color.prefix, task.queue_time, task.rest_of_serving_time, color.postfix,
            )?;

            if i + 1 < self.tasks.len() {
                write!(f, " -> ")?;
            }
        }

        Ok(())
    }
}

impl Kernel {
    pub fn new(dt: f64) -> Self {
        Self {
            dt,
            time_to_add: Config::gen_arrival_time(),
            tasks: VecDeque::new(),
            color_storage: ColorStorage::new(),
        }
    }

    fn add(&mut self) {
        self.tasks.push_back(Task::new());
    }

    fn imitate_time(&self) {
        thread::sleep(Duration::from_secs_f64(self.dt));
    }

    fn update_arrival_timer(&mut self) {
        self.time_to_add -= self.dt;

        if self.time_to_add <= 0.0 {
            self.add();
            self.time_to_add = Config::gen_arrival_time();
        }
    }

    pub fn sync_time(&mut self) {
        self.update_waiting_times();
        self.update_arrival_timer();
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

use std::cmp::Ordering;
use std::collections::VecDeque;
use std::fmt;
use std::thread;
use std::time::Duration;
use terminal_size::{Width, terminal_size};

use crate::config::Config;
use crate::task::Task;

pub struct Kernel<'a> {
    dt: f64,
    time_to_add: f64,
    tasks: VecDeque<Task<'a>>,
}

impl<'a> fmt::Display for Kernel<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.tasks.is_empty() {
            write!(f, "No tasks!")?;
            return Ok(());
        }
        let sum_serve_time = self.summarised_serve_time();
        let t_size = Self::get_terminal_width();
        for (i, task) in self.tasks.iter().enumerate() {
            let prc = task.rest_of_serving_time / sum_serve_time;
            let cnt_zvezd = prc * (t_size as f64);
            let zovvv: usize = cnt_zvezd as usize;
            /*write!(
                f,
                "{}[queue: {:.2}, serving: {:.2}]{}",
                task.color.prefix, task.queue_time, task.rest_of_serving_time, task.color.postfix,
            )?;*/
            write!(
                f,
                "{}{}{}",
                task.color.prefix,
                "*".repeat(zovvv),
                task.color.postfix
            )?;
        }

        Ok(())
    }
}

impl<'a> Kernel<'a> {
    pub fn new(dt: f64) -> Self {
        Self {
            dt,
            time_to_add: Config::gen_arrival_time(),
            tasks: VecDeque::new(),
        }
    }

    fn add(&mut self) {
        self.tasks.push_back(Task::new());
    }

    fn summarised_serve_time(&self) -> f64 {
        self.tasks
            .iter()
            .map(|task| task.rest_of_serving_time)
            .sum()
    }

    fn get_terminal_width() -> usize {
        terminal_size()
            .map(|(Width(w), _)| w as usize)
            .unwrap_or(80)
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

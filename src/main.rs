use rand::rng;
use rand_distr::{Distribution, Exp, LogNormal};
use std::cmp::Ordering;
use std::collections::VecDeque;
use std::fmt;
use std::thread;
use std::time::Duration;

struct Config;

impl Config {
    fn gen_request_time() -> f64 {
        let mut rng = rng();
        let distribution = LogNormal::new(1.5, 0.7).unwrap();
        distribution.sample(&mut rng)
    }

    fn gen_arrival_time() -> f64 {
        let mut rng = rng();

        let mean = 2.0;
        let distribution = Exp::new(1.0 / mean).unwrap();

        distribution.sample(&mut rng)
    }

    fn get_dt() -> f64 {
        1.0
    }
}

struct Task {
    queue_time: f64,
    rest_of_serving_time: f64,
}

impl Task {
    fn new() -> Self {
        Self {
            queue_time: 0.0,
            rest_of_serving_time: Config::gen_request_time(),
        }
    }

    fn serve(&mut self, dt: f64) {
        self.rest_of_serving_time -= dt;
    }
}

struct Kernel {
    dt: f64,
    time_to_add: f64,
    tasks: VecDeque<Task>,
}

impl fmt::Display for Kernel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, task) in self.tasks.iter().enumerate() {
            if i > 0 {
                write!(f, " -> ")?;
            }

            write!(
                f,
                "[queue: {:.2}, serving: {:.2}]",
                task.queue_time, task.rest_of_serving_time
            )?;
        }

        Ok(())
    }
}

impl Kernel {
    fn new(dt: f64) -> Self {
        Self {
            dt,
            time_to_add: Config::gen_arrival_time(),
            tasks: VecDeque::new(),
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

    fn sync_time(&mut self) {
        self.update_waiting_times();
        self.update_arrival_timer();
        self.imitate_time();
    }

    fn update_waiting_times(&mut self) {
        for task in self.tasks.iter_mut().skip(1) {
            task.queue_time += self.dt;
        }
    }

    fn work(&mut self) {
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

fn main() {
    let mut kernel = Kernel::new(Config::get_dt());

    loop {
        kernel.work();
        kernel.sync_time();
        println!("{kernel}");
    }
}

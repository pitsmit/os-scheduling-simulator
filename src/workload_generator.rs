use rand::rng;
use rand_distr::{Distribution, Exp, LogNormal};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::{task::Task, types::Time};

pub struct WorkLoadGenerator {
    time_to_add: Time,
    dt: Time,
}

impl WorkLoadGenerator {
    pub fn new(dt: Time) -> Self {
        Self {
            time_to_add: Self::gen_arrival_time(),
            dt,
        }
    }

    fn gen_request_time() -> Time {
        let mut rng = rng();
        let distribution = LogNormal::new(1.5, 0.7).unwrap();
        distribution.sample(&mut rng)
    }

    fn gen_arrival_time() -> Time {
        let mut rng = rng();
        let mean = 2.0;
        let distribution = Exp::new(1.0 / mean).unwrap();
        distribution.sample(&mut rng)
    }
}

impl Iterator for WorkLoadGenerator {
    type Item = Task;

    fn next(&mut self) -> Option<Self::Item> {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

        self.time_to_add -= self.dt;
        if self.time_to_add <= 0.0 {
            self.time_to_add = Self::gen_arrival_time();

            return Some(Task {
                queue_time: 0.0,
                rest_of_serving_time: Self::gen_request_time(),
                id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            });
        }
        None
    }
}

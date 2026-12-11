use rand::rng;
use rand_distr::{Distribution, Exp, LogNormal};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::{modeling_params::ModelingParams, task::Task, types::Time};

pub struct TaskGenerator<'a> {
    time_to_add: Time,
    params: &'a ModelingParams<'a>,
}

impl<'a> TaskGenerator<'a> {
    pub fn new(params: &'a ModelingParams) -> Self {
        Self {
            time_to_add: 0.0,
            params,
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

impl<'a> Iterator for TaskGenerator<'a> {
    type Item = Task;

    fn next(&mut self) -> Option<Self::Item> {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

        self.time_to_add -= self.params.dt * 10.0;
        if self.time_to_add <= 0.0 {
            self.time_to_add = Self::gen_arrival_time();

            return Some(Task {
                waiting_for_serve: 0.0,
                rest_of_serve: Self::gen_request_time(),
                id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            });
        }
        None
    }
}

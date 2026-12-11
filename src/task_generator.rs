use rand::{RngExt, rng};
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

    fn gen_request_time(&self) -> Time {
        let mut rng = rng();
        let distribution = if rng.random::<f64>() < self.params.percent_of_short_task / 100.0 {
            LogNormal::new(0.2, 0.7).unwrap()
        } else {
            LogNormal::new(1.5, 0.7).unwrap()
        };
        distribution.sample(&mut rng)
    }

    fn gen_arrival_time(&self) -> Time {
        let mut rng = rng();
        let lambda = self.params.arrival_rate;
        let distribution = Exp::new(lambda).unwrap();
        distribution.sample(&mut rng)
    }
}

impl<'a> Iterator for TaskGenerator<'a> {
    type Item = Task;

    fn next(&mut self) -> Option<Self::Item> {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

        self.time_to_add -= self.params.dt;
        if self.time_to_add <= 0.0 {
            self.time_to_add = self.gen_arrival_time();

            return Some(Task {
                waiting_for_serve: 0.0,
                rest_of_serve: self.gen_request_time(),
                id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            });
        }
        None
    }
}

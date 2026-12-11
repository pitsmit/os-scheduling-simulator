use rand_distr::num_traits::abs;

use crate::{
    algho_trait::Work, modeling_params::ModelingParams, task::Task, tasks_container::TaskContainer,
    types::Time,
};

pub struct FCFS<'a> {
    params: &'a ModelingParams<'a>,
    rest_dt_of_previous_step: Time,
}

impl<'a> FCFS<'a> {
    pub fn new(params: &'a ModelingParams) -> Self {
        Self {
            params,
            rest_dt_of_previous_step: 0.0,
        }
    }
}

impl<'a> Work for FCFS<'a> {
    fn dt(&self) -> Time {
        self.params.dt
    }

    fn process(&mut self, tasks: &mut TaskContainer<Task>) {
        let mut dt = self.params.dt + self.rest_dt_of_previous_step;
        while dt > 0.0 {
            if let Some(current) = tasks.front_mut() {
                if current.rest_of_serve > dt {
                    current.rest_of_serve -= dt;
                    dt = 0.0;
                    break;
                }
                dt -= tasks.pop_front().unwrap().rest_of_serve;
            } else {
                break;
            }
        }
        self.rest_dt_of_previous_step = abs(dt);
    }
}

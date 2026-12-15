use crate::{
    modeling_params::ModelingParams, scheduler::algho_trait::Work, task::Task,
    tasks_container::TaskContainer,
};

pub struct FCFS<'a> {
    pub params: &'a ModelingParams,
}

impl<'a> FCFS<'a> {
    pub fn new(params: &'a ModelingParams) -> Self {
        Self { params }
    }
}

impl<'a> Work for FCFS<'a> {
    fn process(&mut self, tasks: &mut TaskContainer<Task>) {
        let mut dt = self.params.dt;
        while dt > 0.0 {
            if let Some(current) = tasks.front_mut() {
                if current.rest_of_serve > dt {
                    current.rest_of_serve -= dt;
                    break;
                }
                dt -= tasks.pop_front().unwrap().rest_of_serve;
            } else {
                break;
            }
        }
    }
}

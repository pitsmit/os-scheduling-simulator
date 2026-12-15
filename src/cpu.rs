use std::thread;
use std::time::Duration;

use crate::{
    cpu_kernel::CpuKernel, scheduler::algho_trait::Work, task::Task,
    tasks_container::TaskContainer, types::Time,
};

pub struct Cpu<'a> {
    pub n_cpus: usize,
    pub cpus: Vec<CpuKernel>,
    algorithm: Box<dyn Work + 'a>,
}

impl<'a> Cpu<'a> {
    pub fn new(n_cpus: usize, algorithm: Box<dyn Work + 'a>) -> Self {
        Self {
            n_cpus,
            cpus: std::iter::repeat_with(CpuKernel::default)
                .take(n_cpus)
                .collect(),
            algorithm,
        }
    }

    pub fn change_algorithm(&mut self, algorithm: Box<dyn Work + 'a>) {
        self.algorithm = algorithm;
    }

    pub fn imitate_time(&self) {
        thread::sleep(Duration::from_secs_f64(0.05));
    }

    pub fn process(&mut self, tasks: &mut TaskContainer<Task>, dt: Time) {
        let mut working_period = dt * self.n_cpus as f64;

        while !tasks.is_empty() && working_period > 0.0 {
            for kernel in &mut self.cpus {
                if !kernel.is_busy() {
                    match tasks.pop_front() {
                        Some(task) => kernel.assign(task),
                        None => continue,
                    }
                }
                if let Some(task) = &mut kernel.task {
                    if task.rest_of_serve > dt {
                        task.rest_of_serve -= dt;
                        working_period -= dt;
                    } else {
                        working_period -= task.rest_of_serve;
                        kernel.release_task();
                    }
                }
            }
        }
    }
}

use std::thread;
use std::time::Duration;

use crate::{algho_trait::Work, cpu_kernel::CpuKernel, task::Task, tasks_container::TaskContainer};

pub struct Cpu<'a> {
    pub n_cpus: usize,
    pub cpus: Vec<CpuKernel>,
    algorithm: Box<dyn Work + 'a>,
}

impl<'a> Cpu<'a> {
    pub fn new(n_cpus: usize, algorithm: Box<dyn Work + 'a>) -> Self {
        Self {
            n_cpus,
            cpus: Vec::new(),
            algorithm,
        }
    }

    pub fn change_algorithm(&mut self, algorithm: Box<dyn Work + 'a>) {
        self.algorithm = algorithm;
    }

    pub fn imitate_time(&self) {
        thread::sleep(Duration::from_secs_f64(0.05));
    }

    pub fn process(&mut self, tasks: &mut TaskContainer<Task>) {
        self.algorithm.process(tasks);
    }
}

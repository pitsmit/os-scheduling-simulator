use std::thread;
use std::time::Duration;

use crate::kernel::Kernel;
use crate::tasks_container::TaskContainer;
use crate::terminal_render::TerminalRender;
use crate::types::Time;
use crate::workload_generator::WorkLoadGenerator;

pub struct FCFS {
    dt: Time,
    kernel: Kernel,
    tasks: TaskContainer,
    generator: WorkLoadGenerator,
    renderer: TerminalRender,
}

impl FCFS {
    pub fn new(dt: Time) -> Self {
        Self {
            dt,
            tasks: TaskContainer::new(),
            generator: WorkLoadGenerator::new(),
            renderer: TerminalRender::new(),
            kernel: Kernel,
        }
    }

    fn imitate_time(&self) {
        thread::sleep(Duration::from_secs_f64(self.dt));
    }

    pub fn run(&mut self) {
        loop {
            self.kernel.process(&mut self.tasks, self.dt);
            self.tasks.update_queue_times(self.dt);
            self.generator.add_task_if_due(&mut self.tasks, self.dt);
            self.imitate_time();
            self.renderer.render(&self.tasks);
        }
    }
}

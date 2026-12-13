use crate::task::Task;

#[derive(Default)]
pub struct CpuKernel {
    task: Option<Task>,
}

impl CpuKernel {
    pub fn is_busy(&self) -> bool {
        self.task.is_some()
    }

    pub fn assign_task(&mut self, task: Task) {
        self.task = Some(task);
    }

    pub fn release_task(&mut self) -> Option<Task> {
        self.task.take()
    }
}

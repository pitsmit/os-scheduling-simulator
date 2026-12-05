use super::color::{Color, color_builder::ColorBuilder};
use crate::{task::Task, task::task_like::TaskLike};

#[derive(Copy, Clone)]
pub struct TerminalTask {
    pub task: Task,
    pub color: &'static Color,
}

impl TerminalTask {
    pub fn new(task: Task) -> Self {
        Self {
            task: task,
            color: ColorBuilder::random(),
        }
    }
}

impl TaskLike for TerminalTask {
    fn task(&self) -> &Task {
        &self.task
    }

    fn task_mut(&mut self) -> &mut Task {
        &mut self.task
    }
}

use super::color::{Color, color_builder::ColorBuilder};
use crate::{task::Task, task::task_like::TaskLike};

#[derive(Copy, Clone)]
pub struct TerminalTask {
    pub task: Task,
    pub color: &'static Color,
}

static DEFAULT_COLOR: Color = Color {
    prefix: "",
    postfix: "",
};

impl Default for TerminalTask {
    fn default() -> Self {
        Self {
            task: Task::default(),
            color: &DEFAULT_COLOR,
        }
    }
}

impl From<Task> for TerminalTask {
    fn from(task: Task) -> Self {
        Self {
            task,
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

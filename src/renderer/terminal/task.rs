use std::fmt::Display;

use super::color::{Color, color_builder::ColorBuilder};
use crate::{task::Task, task::task_like::TaskLike};

#[derive(Copy, Clone)]
pub struct TerminalTask {
    pub task: Task,
    pub color: &'static Color,
    pub star_count: usize,
}

impl Default for TerminalTask {
    fn default() -> Self {
        Self {
            task: Task::default(),
            color: ColorBuilder::random(),
            star_count: 0,
        }
    }
}

impl TerminalTask {
    pub fn change_color(&mut self) {
        self.color = loop {
            let new_c = ColorBuilder::random();
            if new_c != self.color {
                break new_c;
            }
        }
    }
}

impl Display for TerminalTask {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}{}{}",
            self.color.prefix,
            "█".repeat(self.star_count),
            self.color.postfix
        )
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

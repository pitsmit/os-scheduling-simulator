use std::io::Write;
use terminal_size::{Width, terminal_size};

use crate::{
    color::{Color, color_builder::ColorBuilder},
    task::{Task, TaskLike},
    tasks_container::TaskContainer,
};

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

pub struct TerminalRender {
    previos: TaskContainer<TerminalTask>,
}

impl TerminalRender {
    pub fn new() -> Self {
        Self {
            previos: TaskContainer::new(),
        }
    }

    pub fn render(&mut self, storage: &TaskContainer<Task>) {
        if storage.tasks.is_empty() {
            Self::print_with_clean("No tasks!");
            return;
        }
        let sum_serve_time = storage.summarised_serve_time();
        let t_size = Self::get_terminal_width();
        let mut output_container = TaskContainer::new();
        let mut stars_count = Vec::with_capacity(storage.tasks.len());
        for task in storage.tasks.iter() {
            let prc = task.rest_of_serving_time / sum_serve_time;
            let cnt = (prc * t_size as f64) as usize;
            let out_task = if self.previos.tasks.is_empty() {
                TerminalTask::new(*task)
            } else {
                self.terminal_task_from(*task)
            };
            output_container.tasks.push_back(out_task);
            stars_count.push(cnt);
        }
        let last_idx = stars_count.len() - 1;
        let used: usize = stars_count[..last_idx].iter().sum();
        stars_count[last_idx] = t_size.saturating_sub(used);
        let mut output = String::new();
        for (task, count) in output_container.tasks.iter().zip(stars_count.iter()) {
            output.push_str(task.color.prefix);
            output.push_str(&"*".repeat(*count));
            output.push_str(task.color.postfix);
        }
        self.previos = output_container;
        Self::print_with_clean(&output);
    }

    fn print_with_clean(data: &str) {
        print!("\r\x1b[2K{data}");
        std::io::stdout().flush().unwrap();
    }

    pub fn terminal_task_from(&self, task: Task) -> TerminalTask {
        for item in self.previos.tasks.iter() {
            if item.task.id == task.id {
                return TerminalTask {
                    task,
                    color: item.color,
                };
            }
        }
        TerminalTask::new(task)
    }

    fn get_terminal_width() -> usize {
        terminal_size()
            .map(|(Width(w), _)| w as usize)
            .unwrap_or(80)
    }
}

use std::collections::VecDeque;
use std::io::Write;
use terminal_size::{Width, terminal_size};

use crate::{
    color::Color, color::color_builder::ColorBuilder, task::Task, tasks_container::TaskContainer,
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

pub struct TerminalRender {
    previos_tasks: VecDeque<TerminalTask>,
}

impl TerminalRender {
    pub fn new() -> Self {
        Self {
            previos_tasks: VecDeque::new(),
        }
    }

    pub fn render(&mut self, storage: &TaskContainer) {
        if storage.tasks.is_empty() {
            print!("\r\x1b[2KNo tasks!");
            std::io::stdout().flush().unwrap();
            return;
        }
        let sum_serve_time = storage.summarised_serve_time();
        let t_size = Self::get_terminal_width();
        let mut new_output_tasks = VecDeque::new();
        let mut stars_count = Vec::with_capacity(storage.tasks.len());
        for task in storage.tasks.iter() {
            let prc = task.rest_of_serving_time / sum_serve_time;
            let cnt = (prc * t_size as f64) as usize;
            let out_task = if self.previos_tasks.is_empty() {
                TerminalTask::new(*task)
            } else {
                self.terminal_task_from(*task)
            };
            new_output_tasks.push_back(out_task);
            stars_count.push(cnt);
        }
        let last_idx = stars_count.len() - 1;
        let used: usize = stars_count[..last_idx].iter().sum();
        stars_count[last_idx] = t_size.saturating_sub(used);
        let mut output = String::new();
        for (task, count) in new_output_tasks.iter().zip(stars_count.iter()) {
            output.push_str(task.color.prefix);
            output.push_str(&"*".repeat(*count));
            output.push_str(task.color.postfix);
        }
        self.previos_tasks = new_output_tasks;
        print!("\r\x1b[2K{output}");
        std::io::stdout().flush().unwrap();
    }

    pub fn terminal_task_from(&self, task: Task) -> TerminalTask {
        for (_, item) in self.previos_tasks.iter().enumerate() {
            if item.task.id == task.id {
                return TerminalTask {
                    task,
                    color: item.color,
                };
            }
        }
        return TerminalTask::new(task);
    }

    fn get_terminal_width() -> usize {
        terminal_size()
            .map(|(Width(w), _)| w as usize)
            .unwrap_or(80)
    }
}

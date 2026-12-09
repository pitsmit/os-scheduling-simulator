use std::{fmt::Display, io::Write};
use terminal_size::{Width, terminal_size};

pub mod color;
pub mod task;

use self::task::TerminalTask;
use crate::{
    renderer::terminal::color::color_builder::ColorBuilder, task::Task,
    tasks_container::TaskContainer,
};

#[derive(Default)]
pub struct TerminalRender {
    previos: TaskContainer<TerminalTask>,
}

impl TerminalRender {
    pub fn render(&mut self, storage: &TaskContainer<Task>) {
        if storage.is_empty() {
            Self::print_with_clean(&"No tasks!");
            return;
        }
        let sum_serve_time = storage.summarised_serve_time();
        let t_size = Self::get_terminal_width();

        let mut output_container: TaskContainer<TerminalTask> = storage
            .into_iter()
            .map(|task| {
                let prc = task.rest_of_serving_time / sum_serve_time;
                let cnt = (prc * t_size as f64) as usize;
                self.terminal_task_from(task, cnt)
            })
            .collect();

        let used: usize = (&output_container)
            .into_iter()
            .take(output_container.count_tasks().saturating_sub(1))
            .map(|task| task.star_count)
            .sum();

        if let Some(task) = output_container.back_mut() {
            task.star_count = t_size.saturating_sub(used);
        }
        self.previos = output_container;

        Self::print_with_clean(&self.previos);
    }

    fn flush() {
        std::io::stdout().flush().unwrap();
    }

    fn clean_terminal_string() {
        print!("\r\x1b[2K");
    }

    fn print_with_clean<T: Display>(data: &T) {
        Self::clean_terminal_string();
        print!("{data}");
        Self::flush();
    }

    fn terminal_task_from(&self, task: &Task, star_count: usize) -> TerminalTask {
        TerminalTask {
            task: *task,
            color: match self.previos.task_with_id(task.id) {
                Some(t) => t.color,
                None => ColorBuilder::random(),
            },
            star_count,
        }
    }

    fn get_terminal_width() -> usize {
        terminal_size()
            .map(|(Width(w), _)| w as usize)
            .unwrap_or(80)
    }
}

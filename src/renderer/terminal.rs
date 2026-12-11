use std::{fmt::Display, io::Write};
use terminal_size::{Width, terminal_size};

pub mod color;
pub mod task;

use self::task::TerminalTask;
use crate::{
    cpu_config::CPUConfig,
    renderer::{render_trait::Render, terminal::color::color_builder::ColorBuilder},
    task::Task,
    tasks_container::TaskContainer,
};

pub struct Terminal<'a> {
    previos: TaskContainer<TerminalTask>,
    pub cpu: &'a CPUConfig,
}

impl<'a> Render for Terminal<'a> {
    fn render(&mut self, storage: &TaskContainer<Task>) {
        let sum_serve_time = storage.summarised_serve_time();
        let t_size = Self::get_width();

        let mut output_container: TaskContainer<TerminalTask> = storage
            .into_iter()
            .map(|task| {
                let prc = task.rest_of_serve / sum_serve_time;
                let cnt = (prc * t_size as f64) as usize;
                self.terminal_task_from(task, if cnt > 0 { cnt } else { 1 })
            })
            .collect();

        let used: usize = (&output_container)
            .into_iter()
            .take(output_container.count_tasks().saturating_sub(1))
            .map(|task| task.width)
            .sum();

        if let Some(task) = output_container.back_mut() {
            task.width = t_size.saturating_sub(used);
            //println!("{} {} {}", sum_serve_time, used, task.width);
        }

        let mut iter = output_container.iter_mut();

        if let Some(mut previous) = iter.next() {
            for current in iter {
                if previous.color == current.color {
                    current.change_color();
                }
                previous = current;
            }
        }

        self.previos = output_container;
        Self::print_with_clean(&self.previos);
    }
}

impl<'a> Terminal<'a> {
    pub fn new(cpu: &'a CPUConfig) -> Self {
        Self {
            previos: TaskContainer::default(),
            cpu,
        }
    }

    fn flush() {
        std::io::stdout().flush().unwrap();
    }

    fn clean_terminal_string() {
        print!("\r\x1b[2K");
    }

    fn print_with_clean<T: Display>(data: &T) {
        //Self::clean_terminal_string();
        print!("{data}");
        Self::flush();
    }

    fn terminal_task_from(&self, task: &Task, star_count: usize) -> TerminalTask {
        let previous = self.previos.task_with_id(task.id);
        TerminalTask {
            task: *task,
            color: previous.map_or_else(ColorBuilder::random, |t| t.color),
            width: previous.map_or(star_count, |t| star_count.min(t.width)),
        }
    }

    fn get_width() -> usize {
        terminal_size()
            .map(|(Width(w), _)| w as usize)
            .unwrap_or(80)
    }
}

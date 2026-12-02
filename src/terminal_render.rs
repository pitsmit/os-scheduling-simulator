use std::collections::VecDeque;
use std::io::Write;
use terminal_size::{Width, terminal_size};

use crate::task::Task;

mod outputstate {
    use std::collections::VecDeque;

    use crate::{color::Color, color::color_builder::ColorBuilder, task::Task};

    #[derive(Copy, Clone)]
    pub struct OutputTask {
        task: Task,
        pub color: &'static Color,
    }

    impl OutputTask {
        pub fn new(task: Task) -> Self {
            Self {
                task: task,
                color: ColorBuilder::random(),
            }
        }
    }

    pub struct OutputKernelState {
        pub tasks: VecDeque<OutputTask>,
    }

    impl OutputKernelState {
        pub fn new() -> Self {
            Self {
                tasks: VecDeque::new(),
            }
        }

        pub fn output_task_from(&self, task: Task) -> OutputTask {
            for (_, item) in self.tasks.iter().enumerate() {
                if item.task.id == task.id {
                    return OutputTask {
                        task,
                        color: item.color,
                    };
                }
            }
            return OutputTask::new(task);
        }
    }
}

use crate::tasks_container::TaskContainer;
use crate::terminal_render::outputstate::{OutputKernelState, OutputTask};
use crate::types::Time;
pub struct TerminalRender {
    previos_output_state: OutputKernelState,
}

impl TerminalRender {
    pub fn new() -> Self {
        Self {
            previos_output_state: OutputKernelState::new(),
        }
    }

    pub fn render(&mut self, storage: &TaskContainer) {
        let local_tasks = &storage.tasks;
        if local_tasks.is_empty() {
            print!("\r\x1b[2KNo tasks!");
            std::io::stdout().flush().unwrap();
            return;
        }
        let sum_serve_time = Self::summarised_serve_time(local_tasks);
        let t_size = Self::get_terminal_width();
        let mut new_output_tasks = VecDeque::new();
        let mut stars_count = Vec::with_capacity(local_tasks.len());
        for task in local_tasks.iter() {
            let prc = task.rest_of_serving_time / sum_serve_time;
            let cnt = (prc * t_size as f64) as usize;
            let out_task = if self.previos_output_state.tasks.is_empty() {
                OutputTask::new(*task)
            } else {
                self.previos_output_state.output_task_from(*task)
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
        self.previos_output_state.tasks = new_output_tasks;
        print!("\r\x1b[2K{output}");
        std::io::stdout().flush().unwrap();
    }

    fn summarised_serve_time(tasks: &VecDeque<Task>) -> Time {
        tasks.iter().map(|task| task.rest_of_serving_time).sum()
    }

    fn get_terminal_width() -> usize {
        terminal_size()
            .map(|(Width(w), _)| w as usize)
            .unwrap_or(80)
    }
}

pub mod color;
pub mod config;
pub mod kernel;
pub mod task;
pub mod task_builder;
pub mod terminal_render;
pub mod workload_generator;

use crate::config::Config;
use crate::kernel::Kernel;
use crate::terminal_render::TerminalRender;

fn main() {
    let mut kernel = Kernel::new(Config::get_dt());
    let mut t_render = TerminalRender::new();

    loop {
        kernel.work();
        kernel.sync_time();
        t_render.render(&kernel);
    }
}
